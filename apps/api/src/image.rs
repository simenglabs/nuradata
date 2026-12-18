//! Proxy gambar utama artikel berita. Index bersih tidak menyimpan gambar, jadi API
//! membaca URL artikel dari index, mengambil `og:image`/`twitter:image` dari halamannya,
//! lalu menyajikan byte gambar (tervalidasi) dari server sendiri — browser tidak pernah
//! menghubungi situs berita langsung.
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use axum::{
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use reqwest::Url;
use serde_json::{Value, json};
use tokio::sync::{Mutex, Semaphore};

use crate::{
    AppState,
    auth::AuthUser,
    error::ApiError,
    es::NEWS_INDEX,
    netguard::{FetchError, Read, safe_get},
};

const PERMISSION: &str = "dashboard.news";
const MAX_HTML: usize = 768 * 1024;
const MAX_IMAGE: usize = 5 * 1024 * 1024;
const HIT_TTL: Duration = Duration::from_secs(24 * 3600);
/// Artikel memang tanpa gambar / ditolak pengaman.
const MISS_TTL: Duration = Duration::from_secs(6 * 3600);
/// Gagal sementara (timeout, situs error) — cepat dicoba ulang.
const RETRY_TTL: Duration = Duration::from_secs(10 * 60);
const CACHE_BYTES: usize = 96 * 1024 * 1024;
const MAX_OUTBOUND: usize = 8;

#[derive(Clone)]
struct Img {
    mime: &'static str,
    body: Bytes,
}

struct Entry {
    at: Instant,
    ttl: Duration,
    img: Option<Img>,
}

pub struct ImageCache {
    map: Mutex<HashMap<String, Entry>>,
    outbound: Semaphore,
}

impl Default for ImageCache {
    fn default() -> Self {
        Self {
            map: Mutex::new(HashMap::new()),
            outbound: Semaphore::new(MAX_OUTBOUND),
        }
    }
}

impl ImageCache {
    async fn get(&self, id: &str) -> Option<Option<Img>> {
        let map = self.map.lock().await;
        let e = map.get(id)?;
        (e.at.elapsed() < e.ttl).then(|| e.img.clone())
    }

    async fn put(&self, id: String, img: Option<Img>, ttl: Duration) {
        let mut map = self.map.lock().await;
        map.insert(
            id,
            Entry {
                at: Instant::now(),
                ttl,
                img,
            },
        );
        let mut total: usize = map
            .values()
            .filter_map(|e| e.img.as_ref())
            .map(|i| i.body.len())
            .sum();
        while total > CACHE_BYTES {
            let Some(oldest) = map
                .iter()
                .filter(|(_, e)| e.img.is_some())
                .min_by_key(|(_, e)| e.at)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            if let Some(e) = map.remove(&oldest) {
                total -= e.img.map_or(0, |i| i.body.len());
            }
        }
        if map.len() > 20_000 {
            map.retain(|_, e| e.at.elapsed() < e.ttl);
        }
    }
}

/// Tipe gambar dari magic bytes (header Content-Type situs tidak dipercaya). SVG ditolak.
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    match b {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("image/webp"),
        [
            _,
            _,
            _,
            _,
            b'f',
            b't',
            b'y',
            b'p',
            b'a',
            b'v',
            b'i',
            b'f',
            ..,
        ] => Some("image/avif"),
        _ => None,
    }
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let start = from + i;
        from = start + name.len();
        // pastikan nama atribut utuh (didahului spasi)
        if !lower[..start].ends_with(|c: char| c.is_ascii_whitespace()) {
            continue;
        }
        let rest = lower[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let rest_trim = rest.trim_start();
        let offset = tag.len() - rest_trim.len();
        let q = rest_trim.chars().next()?;
        return if q == '"' || q == '\'' {
            let v = &tag[offset + 1..];
            v.find(q).map(|end| &v[..end])
        } else {
            let v = &tag[offset..];
            Some(
                v.split(|c: char| c.is_ascii_whitespace() || c == '>')
                    .next()
                    .unwrap_or(""),
            )
        };
    }
    None
}

/// Cari URL gambar utama dari meta tag halaman artikel.
pub fn find_og_image(html: &str, base: &Url) -> Option<Url> {
    let lower = html.to_ascii_lowercase();
    let mut best: Option<(u8, String)> = None;
    let mut pos = 0;
    while let Some(i) = lower[pos..].find("<meta") {
        let start = pos + i;
        let end = lower[start..].find('>').map_or(lower.len(), |e| start + e);
        let tag = &html[start..end];
        pos = end;
        let key = attr(tag, "property")
            .or_else(|| attr(tag, "name"))
            .unwrap_or("")
            .to_ascii_lowercase();
        let rank = match key.as_str() {
            "og:image:secure_url" => 0,
            "og:image" | "og:image:url" => 1,
            "twitter:image" | "twitter:image:src" => 2,
            _ => continue,
        };
        if let Some(c) = attr(tag, "content").filter(|c| !c.trim().is_empty())
            && best.as_ref().is_none_or(|(r, _)| rank < *r)
        {
            best = Some((rank, c.trim().replace("&amp;", "&")));
        }
        if lower[start..].starts_with("</head") {
            break;
        }
    }
    best.and_then(|(_, u)| base.join(&u).ok())
}

fn valid_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

type Resolved = (Option<Img>, Duration);
const MISS: Resolved = (None, MISS_TTL);

fn miss_for(e: &FetchError) -> Resolved {
    match e {
        FetchError::Failed(_) => (None, RETRY_TTL),
        FetchError::Blocked(_) | FetchError::TooLarge => MISS,
    }
}

async fn resolve_image(state: &AppState, id: &str) -> Result<Resolved, ApiError> {
    // 1) URL artikel dari index bersih
    let res = state
        .es
        .search(
            NEWS_INDEX,
            &json!({ "size": 1, "_source": ["url"], "query": { "ids": { "values": [id] } } }),
        )
        .await?;
    let Some(article) = res
        .pointer("/hits/hits/0/_source/url")
        .and_then(Value::as_str)
    else {
        return Err(ApiError::NotFound);
    };
    let Ok(article) = Url::parse(article) else {
        return Ok(MISS);
    };

    let _permit = state
        .images
        .outbound
        .acquire()
        .await
        .map_err(|_| ApiError::Upstream("semaphore".into()))?;
    // 2) halaman artikel → og:image
    let page = match safe_get(
        article,
        "text/html,application/xhtml+xml",
        MAX_HTML,
        Duration::from_secs(8),
        Read::Head,
    )
    .await
    {
        Ok(p) if p.content_type.contains("html") || p.content_type.is_empty() => p,
        Ok(_) => return Ok(MISS),
        Err(e) => {
            tracing::debug!(%id, error = %e, "halaman artikel gagal");
            return Ok(MISS);
        }
    };
    let html = String::from_utf8_lossy(&page.body);
    let Some(img_url) = find_og_image(&html, &page.url) else {
        return Ok(MISS);
    };

    // 3) gambar → validasi magic bytes
    match safe_get(
        img_url,
        "image/avif,image/webp,image/png,image/jpeg,image/gif;q=0.8",
        MAX_IMAGE,
        Duration::from_secs(10),
        Read::Full,
    )
    .await
    {
        Ok(f) => Ok(match sniff(&f.body) {
            Some(mime) => (Some(Img { mime, body: f.body }), HIT_TTL),
            None => MISS,
        }),
        Err(e) => {
            tracing::debug!(%id, error = %e, "gambar gagal");
            Ok(miss_for(&e))
        }
    }
}

/// GET /api/v1/news/{id}/image
pub async fn news_image(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    if !user.can(PERMISSION) {
        return Err(ApiError::Forbidden);
    }
    state
        .limits
        .image
        .check(&user.id)
        .map_err(ApiError::RateLimited)?;
    if !valid_id(&id) {
        return Err(ApiError::BadRequest("id tidak valid".into()));
    }

    let img = match state.images.get(&id).await {
        Some(cached) => cached,
        None => {
            let (img, ttl) = resolve_image(&state, &id).await?;
            state.images.put(id.clone(), img.clone(), ttl).await;
            img
        }
    };
    let Some(img) = img else {
        // 404 juga di-cache browser sebentar agar tidak diminta berulang.
        return Ok((
            StatusCode::NOT_FOUND,
            [(header::CACHE_CONTROL, "private, max-age=3600")],
        )
            .into_response());
    };
    let mut res = img.body.into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(img.mime));
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=86400"),
    );
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    h.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("inline"),
    );
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_og_image_in_any_attr_order() {
        let base = Url::parse("https://news.example.com/a/b").unwrap();
        let html = r#"<html><head><meta name="twitter:image" content="https://cdn.example.com/t.jpg">
            <meta content='/img/og.jpg?w=1&amp;h=2' property='og:image'></head>"#;
        assert_eq!(
            find_og_image(html, &base).unwrap().as_str(),
            "https://news.example.com/img/og.jpg?w=1&h=2"
        );
    }

    #[test]
    fn falls_back_to_twitter_image() {
        let base = Url::parse("https://x.example/").unwrap();
        let html = r#"<meta name="twitter:image" content="https://cdn.example/t.png">"#;
        assert_eq!(
            find_og_image(html, &base).unwrap().as_str(),
            "https://cdn.example/t.png"
        );
        assert!(find_og_image("<meta name='description' content='x'>", &base).is_none());
    }

    #[test]
    fn sniffs_images_and_rejects_svg_html() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(b"<svg xmlns=\"http://www.w3.org/2000/svg\">"), None);
        assert_eq!(sniff(b"<!doctype html>"), None);
    }

    #[test]
    fn id_validation() {
        assert!(valid_id("abc_DEF-123"));
        assert!(!valid_id("../etc/passwd"));
        assert!(!valid_id(""));
    }
}
