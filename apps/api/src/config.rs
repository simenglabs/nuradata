//! Konfigurasi dari environment (.env di root monorepo dimuat oleh `dotenvy`).
use std::net::IpAddr;

#[derive(Clone, Debug)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
    pub es_host: String,
    pub es_username: String,
    pub es_password: String,
    pub pocketbase_url: String,
    /// Permintaan data per user per menit.
    pub rate_data_per_min: u32,
    /// Permintaan gambar per user per menit.
    pub rate_image_per_min: u32,
    /// Semua permintaan per IP per menit (web server berbagi satu IP, jadi longgar).
    pub rate_ip_per_min: u32,
}

fn num<T: std::str::FromStr>(k: &str, default: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let req = |k: &str| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| format!("{k} wajib diisi"))
        };
        Ok(Self {
            // Bawaan hanya localhost: API dipanggil server SvelteKit, bukan publik.
            host: num("HOST", IpAddr::from([127, 0, 0, 1])),
            port: num("PORT", 8080),
            es_host: req("ES_HOST")?.trim_end_matches('/').to_string(),
            es_username: req("ES_USERNAME")?,
            es_password: req("ES_PASSWORD")?,
            pocketbase_url: req("POCKETBASE_URL")?.trim_end_matches('/').to_string(),
            rate_data_per_min: num("RATE_LIMIT_DATA_PER_MIN", 120),
            rate_image_per_min: num("RATE_LIMIT_IMAGE_PER_MIN", 600),
            rate_ip_per_min: num("RATE_LIMIT_IP_PER_MIN", 3000),
        })
    }
}
