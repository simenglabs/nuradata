//! Rate limit token-bucket di memori (satu instance API). Kunci bebas: id user, IP, dll.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

const MAX_KEYS: usize = 50_000;

pub struct Limiter {
    per_sec: f64,
    burst: f64,
    buckets: Mutex<HashMap<String, (f64, Instant)>>,
}

impl Limiter {
    /// `per_min` permintaan per menit, dengan lonjakan sampai `burst`.
    pub fn new(per_min: u32, burst: u32) -> Self {
        Self {
            per_sec: f64::from(per_min.max(1)) / 60.0,
            burst: f64::from(burst.max(1)),
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// `Ok` bila boleh lanjut; `Err(detik)` = tunggu sebelum mencoba lagi.
    pub fn check(&self, key: &str) -> Result<(), u64> {
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() >= MAX_KEYS {
            // Buang bucket yang sudah penuh kembali (tidak aktif).
            let full = Duration::from_secs_f64(self.burst / self.per_sec);
            map.retain(|_, (_, at)| now.duration_since(*at) < full);
        }
        let (tokens, at) = map.entry(key.to_string()).or_insert((self.burst, now));
        *tokens = (*tokens + now.duration_since(*at).as_secs_f64() * self.per_sec).min(self.burst);
        *at = now;
        if *tokens >= 1.0 {
            *tokens -= 1.0;
            Ok(())
        } else {
            Err(((1.0 - *tokens) / self.per_sec).ceil().max(1.0) as u64)
        }
    }
}

pub struct Limits {
    /// Semua permintaan per IP koneksi.
    pub ip: Limiter,
    /// Token tidak sah per IP (melindungi PocketBase dari tebakan token).
    pub auth_fail: Limiter,
    /// Endpoint data per user.
    pub data: Limiter,
    /// Proxy gambar per user (satu halaman berita = banyak gambar).
    pub image: Limiter,
    /// Pertanyaan chatbot per user (tiap pertanyaan = 2 panggilan model).
    pub chat: Limiter,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_burst_then_blocks() {
        let l = Limiter::new(60, 3);
        assert!(l.check("a").is_ok());
        assert!(l.check("a").is_ok());
        assert!(l.check("a").is_ok());
        let wait = l.check("a").unwrap_err();
        assert!(wait >= 1);
        // kunci lain tidak terpengaruh
        assert!(l.check("b").is_ok());
    }
}
