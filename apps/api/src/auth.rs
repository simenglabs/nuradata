//! Validasi sesi PocketBase. Web (SvelteKit) meneruskan token pengguna sebagai
//! `Authorization: Bearer <token>`; API memastikan token masih sah dan role-nya
//! punya akses menu yang diminta. Hasil validasi di-cache singkat per token.
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};
use serde_json::Value;
use std::net::SocketAddr;
use tokio::sync::Mutex;

use crate::{AppState, error::ApiError};

const CACHE_TTL: Duration = Duration::from_secs(60);
/// Token yang ditolak PocketBase di-cache agar tidak dicek berulang.
const DENY_TTL: Duration = Duration::from_secs(60);
const MAX_TOKEN_LEN: usize = 4096;
const DEFAULT_ROLE: &str = "user";

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: String,
    pub role: String,
    pub menus: Vec<String>,
}

impl AuthUser {
    pub fn can(&self, key: &str) -> bool {
        self.role == "superadmin" || self.menus.iter().any(|m| m == key)
    }
}

#[derive(Clone, Default)]
pub struct AuthCache(Arc<Mutex<HashMap<String, (Instant, AuthUser)>>>);

#[derive(Clone, Default)]
pub struct DenyCache(Arc<Mutex<HashMap<String, Instant>>>);

#[derive(Clone)]
pub struct PocketBase {
    http: reqwest::Client,
    url: String,
    cache: AuthCache,
    deny: DenyCache,
}

fn menu_keys(role: Option<&Value>) -> Vec<String> {
    role.and_then(|r| r.pointer("/expand/menus"))
        .and_then(Value::as_array)
        .map(|ms| {
            ms.iter()
                .filter_map(|m| m.get("key").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

impl PocketBase {
    pub fn new(http: reqwest::Client, url: String) -> Self {
        Self {
            http,
            url,
            cache: AuthCache::default(),
            deny: DenyCache::default(),
        }
    }

    async fn is_denied(&self, token: &str) -> bool {
        let mut deny = self.deny.0.lock().await;
        if deny.len() > 10_000 {
            deny.retain(|_, at| at.elapsed() < DENY_TTL);
        }
        deny.get(token).is_some_and(|at| at.elapsed() < DENY_TTL)
    }

    async fn verify(&self, token: &str) -> Result<AuthUser, ApiError> {
        if let Some((at, user)) = self.cache.0.lock().await.get(token).cloned()
            && at.elapsed() < CACHE_TTL
        {
            return Ok(user);
        }

        let res = self
            .http
            .post(format!(
                "{}/api/collections/users/auth-refresh?expand=role,role.menus",
                self.url
            ))
            .header("authorization", token)
            .send()
            .await?;
        if matches!(res.status().as_u16(), 400 | 401 | 403 | 404) {
            self.deny
                .0
                .lock()
                .await
                .insert(token.to_string(), Instant::now());
            return Err(ApiError::Unauthorized);
        }
        if !res.status().is_success() {
            return Err(ApiError::Upstream(format!("PocketBase {}", res.status())));
        }
        let body: Value = res.json().await?;
        let record = body.get("record").ok_or(ApiError::Unauthorized)?;
        let role = record.pointer("/expand/role");

        let (role_slug, menus) = match role {
            Some(r) => (
                r.get("slug")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                menu_keys(Some(r)),
            ),
            None => {
                // Akun tanpa role → role bawaan.
                let filter = format!("slug='{DEFAULT_ROLE}'");
                let roles: Value = self
                    .http
                    .get(format!(
                        "{}/api/collections/roles/records?perPage=1&expand=menus&filter={}",
                        self.url,
                        urlencode(&filter)
                    ))
                    .header("authorization", token)
                    .send()
                    .await?
                    .json()
                    .await?;
                (
                    DEFAULT_ROLE.to_string(),
                    menu_keys(roles.pointer("/items/0")),
                )
            }
        };

        let user = AuthUser {
            id: record
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            role: role_slug,
            menus,
        };
        tracing::debug!(user = %user.id, role = %user.role, "sesi divalidasi");
        let mut cache = self.cache.0.lock().await;
        cache.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
        cache.insert(token.to_string(), (Instant::now(), user.clone()));
        Ok(user)
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map_or_else(|| "unknown".to_string(), |c| c.0.ip().to_string());
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.strip_prefix("Bearer ").unwrap_or(v).trim())
            .filter(|t| valid_token_shape(t));
        let Some(token) = token else {
            return Err(fail(state, &ip));
        };
        if state.pb.is_denied(token).await {
            return Err(fail(state, &ip));
        }
        match state.pb.verify(token).await {
            Err(ApiError::Unauthorized) => Err(fail(state, &ip)),
            other => other,
        }
    }
}

/// Bentuk token wajar: JWT ASCII tanpa spasi, panjang terbatas.
fn valid_token_shape(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= MAX_TOKEN_LEN
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'='))
}

/// Gagal autentikasi dihitung per IP; terlalu sering → 429.
fn fail(state: &AppState, ip: &str) -> ApiError {
    match state.limits.auth_fail.check(ip) {
        Ok(()) => ApiError::Unauthorized,
        Err(wait) => {
            tracing::warn!(%ip, "terlalu banyak token tidak sah");
            ApiError::RateLimited(wait)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn superadmin_can_everything() {
        let u = AuthUser {
            id: "x".into(),
            role: "superadmin".into(),
            menus: vec![],
        };
        assert!(u.can("dashboard"));
    }

    #[test]
    fn menu_based_permission() {
        let u = AuthUser {
            id: "x".into(),
            role: "user".into(),
            menus: vec!["dashboard".into()],
        };
        assert!(u.can("dashboard"));
        assert!(!u.can("admin.users"));
    }

    #[test]
    fn token_shape() {
        assert!(valid_token_shape("eyJhbGciOi.eyJpZCI6.sig-_"));
        assert!(!valid_token_shape(""));
        assert!(!valid_token_shape("a b"));
        assert!(!valid_token_shape(&"a".repeat(5000)));
    }

    #[test]
    fn urlencode_filter() {
        assert_eq!(urlencode("slug='user'"), "slug%3D%27user%27");
    }
}
