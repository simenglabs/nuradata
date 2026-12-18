//! Pengaman SSRF untuk permintaan keluar ke URL dari data (artikel/gambar).
//! Hanya http(s) port standar ke IP publik; DNS di-resolve sekali lalu dikunci
//! (mencegah DNS rebinding); redirect diikuti manual dan dicek ulang tiap lompatan.
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};

use bytes::{Bytes, BytesMut};
use reqwest::{Url, header};

const MAX_REDIRECTS: usize = 3;

#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("URL ditolak: {0}")]
    Blocked(&'static str),
    #[error("gagal: {0}")]
    Failed(String),
    #[error("terlalu besar")]
    TooLarge,
}

fn v4_public(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || o[0] == 0
        || (o[0] == 100 && (64..128).contains(&o[1])) // CGNAT
        || (o[0] == 192 && o[1] == 0 && o[2] == 0)
        || (o[0] == 198 && (18..20).contains(&o[1])) // benchmark
        || o[0] >= 240)
}

pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4_public(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return v4_public(v4);
            }
            let s = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // unique local
                || (s[0] & 0xffc0) == 0xfe80 // link local
                || (s[0] == 0x2001 && s[1] == 0x0db8) // dokumentasi
                || (s[0] == 0x64 && s[1] == 0xff9b) // NAT64
                || v6 == Ipv6Addr::UNSPECIFIED)
        }
    }
}

/// Validasi bentuk URL sebelum resolve.
pub fn check_url(url: &Url) -> Result<(), FetchError> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(FetchError::Blocked("skema"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(FetchError::Blocked("kredensial di URL"));
    }
    match url.port_or_known_default() {
        Some(80 | 443) => {}
        _ => return Err(FetchError::Blocked("port")),
    }
    match url.host() {
        Some(url::Host::Domain(d))
            if d.eq_ignore_ascii_case("localhost")
                || d.ends_with(".localhost")
                || d.ends_with(".internal")
                || d.ends_with(".local") =>
        {
            Err(FetchError::Blocked("host internal"))
        }
        Some(url::Host::Ipv4(ip)) if !is_public(IpAddr::V4(ip)) => {
            Err(FetchError::Blocked("IP privat"))
        }
        Some(url::Host::Ipv6(ip)) if !is_public(IpAddr::V6(ip)) => {
            Err(FetchError::Blocked("IP privat"))
        }
        None => Err(FetchError::Blocked("tanpa host")),
        _ => Ok(()),
    }
}

async fn resolve_public(url: &Url) -> Result<Vec<SocketAddr>, FetchError> {
    let host = url.host_str().ok_or(FetchError::Blocked("tanpa host"))?;
    let port = url.port_or_known_default().unwrap_or(443);
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let addrs: Vec<SocketAddr> = tokio::time::timeout(
        Duration::from_secs(3),
        tokio::net::lookup_host((host, port)),
    )
    .await
    .map_err(|_| FetchError::Failed("DNS timeout".into()))?
    .map_err(|e| FetchError::Failed(format!("DNS: {e}")))?
    .collect();
    let public = pick_public(&addrs);
    if public.is_empty() {
        return Err(FetchError::Blocked("resolve ke IP privat"));
    }
    Ok(public)
}

/// Pilih alamat publik saja (maks. 3); alamat privat diabaikan, bukan menggagalkan host.
/// Aman dari DNS rebinding karena koneksi dikunci ke alamat-alamat yang lolos ini.
/// Perlu untuk jaringan DNS64/NAT64 yang menambahkan IPv6 sintetis (mis. fd00::/8)
/// di samping IPv4 publik. IPv4 didahulukan: banyak server tanpa rute IPv6.
fn pick_public(addrs: &[SocketAddr]) -> Vec<SocketAddr> {
    let mut out: Vec<SocketAddr> = addrs
        .iter()
        .copied()
        .filter(|a| is_public(a.ip()))
        .collect();
    out.sort_by_key(|a| !a.is_ipv4());
    out.dedup();
    out.truncate(3);
    out
}

/// Pesan error lengkap (reqwest menyembunyikan penyebab di `source()`).
fn chain(e: &dyn std::error::Error) -> String {
    let mut out = e.to_string();
    let mut cur = e.source();
    while let Some(c) = cur {
        out.push_str(": ");
        out.push_str(&c.to_string());
        cur = c.source();
    }
    out
}

pub struct Fetched {
    pub url: Url,
    pub content_type: String,
    pub body: Bytes,
}

/// Cara membaca body.
#[derive(Clone, Copy)]
pub enum Read {
    /// Seluruh body; lebih dari batas → `TooLarge`.
    Full,
    /// HTML: berhenti setelah `</head>` atau di batas ukuran (cukup untuk meta tag).
    Head,
}

/// GET aman dengan batas ukuran `max_bytes` dan waktu `timeout`.
pub async fn safe_get(
    start: Url,
    accept: &str,
    max_bytes: usize,
    timeout: Duration,
    read: Read,
) -> Result<Fetched, FetchError> {
    let mut url = start;
    for _ in 0..=MAX_REDIRECTS {
        check_url(&url)?;
        let addrs = resolve_public(&url).await?;
        let host = url.host_str().unwrap_or_default().to_string();
        // Coba alamat berikutnya hanya bila gagal terhubung (mis. rute IPv4 putus).
        let mut sent = None;
        for (i, addr) in addrs.iter().enumerate() {
            let client = reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .resolve(&host, *addr)
                .timeout(timeout)
                .connect_timeout(Duration::from_secs(4))
                .user_agent("Mozilla/5.0 (compatible; Nuradata360-ImageProxy/1.0)")
                .build()
                .map_err(|e| FetchError::Failed(chain(&e)))?;
            match client
                .get(url.clone())
                .header(header::ACCEPT, accept)
                .send()
                .await
            {
                Ok(r) => {
                    sent = Some(r);
                    break;
                }
                Err(e) if e.is_connect() && i + 1 < addrs.len() => continue,
                Err(e) => return Err(FetchError::Failed(chain(&e))),
            }
        }
        let mut res = sent.ok_or(FetchError::Failed("tak ada alamat".into()))?;

        if res.status().is_redirection() {
            let loc = res
                .headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or(FetchError::Failed("redirect tanpa lokasi".into()))?;
            url = url
                .join(loc)
                .map_err(|_| FetchError::Blocked("redirect tidak valid"))?;
            continue;
        }
        if !res.status().is_success() {
            return Err(FetchError::Failed(format!("status {}", res.status())));
        }
        if matches!(read, Read::Full) && res.content_length().is_some_and(|n| n > max_bytes as u64)
        {
            return Err(FetchError::TooLarge);
        }
        let content_type = res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let mut buf = BytesMut::new();
        while let Some(chunk) = res
            .chunk()
            .await
            .map_err(|e| FetchError::Failed(chain(&e)))?
        {
            if buf.len() + chunk.len() > max_bytes {
                if matches!(read, Read::Head) {
                    buf.extend_from_slice(&chunk[..max_bytes - buf.len()]);
                    break;
                }
                return Err(FetchError::TooLarge);
            }
            let scan_from = buf.len().saturating_sub(8);
            buf.extend_from_slice(&chunk);
            if matches!(read, Read::Head)
                && buf[scan_from..]
                    .windows(7)
                    .any(|w| w.eq_ignore_ascii_case(b"</head>"))
            {
                break;
            }
        }
        return Ok(Fetched {
            url,
            content_type,
            body: buf.freeze(),
        });
    }
    Err(FetchError::Failed("terlalu banyak redirect".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_public_ignoring_dns64_private() {
        let sa = |s: &str| s.parse::<SocketAddr>().unwrap();
        let mixed = [
            sa("[fd00:aa:bb:21a0::b7b6:5ca5]:443"),
            sa("183.182.92.165:443"),
        ];
        assert_eq!(pick_public(&mixed), vec![sa("183.182.92.165:443")]);
        let both = [sa("[2402:a000:203::102]:443"), sa("203.190.242.102:443")];
        assert_eq!(pick_public(&both), vec![both[1], both[0]]);
        assert!(pick_public(&[sa("10.0.0.1:443"), sa("[fd00::1]:443")]).is_empty());
        assert!(pick_public(&[sa("127.0.0.1:443")]).is_empty());
        assert!(pick_public(&[]).is_empty());
    }

    fn blocked(u: &str) -> bool {
        check_url(&Url::parse(u).unwrap()).is_err()
    }

    #[test]
    fn blocks_internal_targets() {
        for u in [
            "file:///etc/passwd",
            "ftp://example.com/a",
            "http://localhost/",
            "http://127.0.0.1/",
            "http://10.0.0.5/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data",
            "http://[::1]/",
            "http://[fd00::1]/",
            "http://[::ffff:127.0.0.1]/",
            "http://100.64.0.1/",
            "http://example.com:8080/",
            "http://user:pw@example.com/",
            "http://metadata.internal/",
        ] {
            assert!(blocked(u), "{u} harus diblokir");
        }
    }

    #[test]
    fn allows_public_web() {
        assert!(!blocked("https://www.detik.com/a.jpg"));
        assert!(!blocked("http://93.184.216.34/x.png"));
    }
}
