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
/// Role bawaan (tier Free): akun tanpa role dan langganan yang sudah habis.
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
        // Langganan habis → role bawaan (Free). Sama dengan `isPlanExpired` di web.
        let role = record
            .pointer("/expand/role")
            .filter(|r| !plan_expired(r, record, &pb_now()));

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

/// Role internal tidak berlangganan sehingga tidak pernah kedaluwarsa.
const STAFF_ROLES: [&str; 2] = ["superadmin", "admin"];

fn plan_expired(role: &Value, record: &Value, now: &str) -> bool {
    let slug = role.get("slug").and_then(Value::as_str).unwrap_or_default();
    if STAFF_ROLES.contains(&slug) {
        return false;
    }
    record
        .get("plan_until")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        // Format PocketBase "YYYY-MM-DD HH:MM:SS.sssZ" bisa dibandingkan sebagai teks.
        .is_some_and(|until| until <= now)
}

/// Waktu sekarang (UTC) dalam format tanggal PocketBase.
fn pb_now() -> String {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = d.as_secs();
    let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    // Konversi hari sejak epoch → tanggal sipil (algoritma Howard Hinnant).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02}.{:03}Z",
        d.subsec_millis()
    )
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
    fn pb_now_matches_pocketbase_format() {
        let now = pb_now();
        assert_eq!(now.len(), "2026-12-20 10:00:00.000Z".len());
        assert!(now.as_str() > "2026-01-01" && now.ends_with('Z'));
    }

    #[test]
    fn plan_expiry() {
        let now = "2026-12-20 10:00:00.000Z";
        let elite = serde_json::json!({ "slug": "elite" });
        let admin = serde_json::json!({ "slug": "admin" });
        let past = serde_json::json!({ "plan_until": "2026-12-01 00:00:00.000Z" });
        let future = serde_json::json!({ "plan_until": "2027-01-01 00:00:00.000Z" });
        let none = serde_json::json!({ "plan_until": "" });
        assert!(plan_expired(&elite, &past, now));
        assert!(!plan_expired(&elite, &future, now));
        assert!(!plan_expired(&elite, &none, now));
        assert!(!plan_expired(&admin, &past, now));
    }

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
