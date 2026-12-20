//! Harga saham terbaru dari Yahoo Finance (endpoint chart publik), diambil saat halaman
//! emiten dibuka bila data tersimpan sudah basi — tanpa penjadwal.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use serde_json::Value;

/// Index harga hasil ambil-saat-buka; terpisah dari `saham-idx-prices-daily` milik pipeline.
pub const LIVE_INDEX: &str = "saham-idx-prices-live";
/// Selisih WIB terhadap UTC (detik).
const WIB: i64 = 7 * 3600;
/// Jendela jam bursa (WIB, detik sejak tengah malam): 09:00–16:15, termasuk jeda penutupan.
const SESSION_OPEN: i64 = 9 * 3600;
const SESSION_END: i64 = 16 * 3600 + 15 * 60;
/// Saat bursa buka, data dianggap basi setelah 15 menit.
const INTRADAY_TTL: i64 = 15 * 60;
/// Jeda minimal antar percobaan ambil untuk ticker yang sama (juga saat gagal).
const RETRY_GAP: Duration = Duration::from_secs(5 * 60);

pub fn live_index_mapping() -> Value {
    serde_json::json!({
        "settings": { "number_of_replicas": 0 },
        "mappings": { "properties": {
            "ticker": { "type": "keyword" },
            "date": { "type": "date", "format": "yyyy-MM-dd" },
            "open": { "type": "double" },
            "high": { "type": "double" },
            "low": { "type": "double" },
            "close": { "type": "double" },
            "volume": { "type": "long" },
            "fetched_at": { "type": "date", "format": "epoch_second" },
            "source": { "type": "keyword" }
        } }
    })
}

/// Hari sipil (y, m, d) dari jumlah hari sejak 1970-01-01 (algoritme Howard Hinnant).
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Tanggal WIB `YYYY-MM-DD` dari epoch detik.
pub fn wib_date(epoch: i64) -> String {
    let (y, m, d) = civil_from_days((epoch + WIB).div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Epoch → "YYYY-MM-DD HH.MM" (WIB).
pub fn wib_time(epoch: i64) -> String {
    let local = epoch + WIB;
    let secs = local.rem_euclid(86_400);
    format!(
        "{} {:02}.{:02}",
        wib_date(epoch),
        secs / 3600,
        secs % 3600 / 60
    )
}

/// Batas waktu: data yang diambil sebelum ini dianggap basi.
/// Saat jam bursa → 15 menit lalu; di luar jam bursa → akhir sesi bursa terakhir
/// (hari kerja; libur nasional cukup tertangani karena sesudah satu ambil data jadi segar).
pub fn stale_before(now: i64) -> i64 {
    let local = now + WIB;
    let day = local.div_euclid(86_400);
    let secs = local.rem_euclid(86_400);
    // 1970-01-01 = Kamis → (day + 3) % 7: 0 = Senin … 6 = Minggu.
    let weekday = |d: i64| (d + 3).rem_euclid(7);
    if weekday(day) < 5 && (SESSION_OPEN..SESSION_END).contains(&secs) {
        return now - INTRADAY_TTL;
    }
    let mut d = if weekday(day) < 5 && secs >= SESSION_END {
        day
    } else {
        day - 1
    };
    while weekday(d) >= 5 {
        d -= 1;
    }
    d * 86_400 + SESSION_END - WIB
}

/// Rentang ambil Yahoo agar celah sejak tanggal tersimpan terakhir ikut terisi.
pub fn range_for_gap(gap_days: i64) -> &'static str {
    match gap_days {
        i64::MIN..=4 => "5d",
        5..=28 => "1mo",
        29..=85 => "3mo",
        86..=175 => "6mo",
        _ => "1y",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub date: String,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: f64,
    pub volume: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Quote {
    /// Waktu harga terakhir di bursa (epoch detik); 0 bila tak diketahui.
    pub time: i64,
    pub bars: Vec<Bar>,
}

/// Urai respons `v8/finance/chart`: bar harian (tanggal WIB) + harga terakhir.
pub fn parse_chart(v: &Value) -> Result<Quote, String> {
    if let Some(e) = v.pointer("/chart/error").filter(|e| !e.is_null()) {
        return Err(e["description"].as_str().unwrap_or("error").to_string());
    }
    let r = v.pointer("/chart/result/0").ok_or("hasil kosong")?;
    let ts = r["timestamp"].as_array().cloned().unwrap_or_default();
    let q = &r["indicators"]["quote"][0];
    let at = |k: &str, i: usize| q[k].get(i).and_then(Value::as_f64);
    let mut bars: Vec<Bar> = Vec::with_capacity(ts.len());
    for (i, t) in ts.iter().enumerate() {
        let (Some(t), Some(close)) = (t.as_i64(), at("close", i)) else {
            continue;
        };
        let bar = Bar {
            date: wib_date(t),
            open: at("open", i),
            high: at("high", i),
            low: at("low", i),
            close,
            volume: q["volume"].get(i).and_then(Value::as_u64),
        };
        // Yahoo kadang mengirim dua titik untuk hari berjalan; ambil yang terakhir.
        match bars.last_mut() {
            Some(last) if last.date == bar.date => *last = bar,
            _ => bars.push(bar),
        }
    }
    let meta = &r["meta"];
    let price = meta["regularMarketPrice"]
        .as_f64()
        .or_else(|| bars.last().map(|b| b.close))
        .ok_or("tanpa harga")?;
    let time = meta["regularMarketTime"].as_i64().unwrap_or_default();
    // Harga terakhir menimpa bar hari itu (bar harian bisa tertinggal beberapa menit).
    if time > 0 {
        let today = wib_date(time);
        match bars.last_mut() {
            Some(last) if last.date == today => last.close = price,
            Some(last) if last.date > today => {}
            _ => bars.push(Bar {
                date: today,
                open: None,
                high: None,
                low: None,
                close: price,
                volume: None,
            }),
        }
    }
    Ok(Quote { time, bars })
}

pub async fn fetch(http: &reqwest::Client, ticker: &str, range: &str) -> Result<Quote, String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{ticker}.JK?range={range}&interval=1d"
    );
    let res = http
        .get(url)
        // Yahoo menolak user-agent non-peramban.
        .header("user-agent", "Mozilla/5.0")
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = res.status();
    let v: Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() && v.pointer("/chart/error").is_none() {
        return Err(format!("HTTP {status}"));
    }
    parse_chart(&v)
}

/// Pembatas percobaan ambil per ticker (dalam proses) agar Yahoo tidak dibanjiri.
#[derive(Default)]
pub struct Throttle(Mutex<HashMap<String, Instant>>);

impl Throttle {
    /// `true` bila boleh mencoba sekarang (dan catat percobaannya).
    pub fn try_acquire(&self, ticker: &str) -> bool {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if m.len() > 4096 {
            m.retain(|_, t| now.duration_since(*t) < RETRY_GAP);
        }
        match m.get(ticker) {
            Some(t) if now.duration_since(*t) < RETRY_GAP => false,
            _ => {
                m.insert(ticker.to_string(), now);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // 2026-12-18 (Jumat) 00:00 WIB = 2026-12-17 17:00 UTC.
    const FRI_MIDNIGHT_WIB: i64 = 1_797_526_800;

    #[test]
    fn dates_in_wib() {
        assert_eq!(wib_date(0), "1970-01-01");
        assert_eq!(wib_date(FRI_MIDNIGHT_WIB), "2026-12-18");
        assert_eq!(wib_date(FRI_MIDNIGHT_WIB - 1), "2026-12-17");
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn intraday_ttl_during_session() {
        let ten_am = FRI_MIDNIGHT_WIB + 10 * 3600;
        assert_eq!(stale_before(ten_am), ten_am - INTRADAY_TTL);
    }

    #[test]
    fn after_close_uses_todays_session_end() {
        let eight_pm = FRI_MIDNIGHT_WIB + 20 * 3600;
        assert_eq!(stale_before(eight_pm), FRI_MIDNIGHT_WIB + SESSION_END);
    }

    #[test]
    fn weekend_and_early_morning_use_previous_weekday() {
        let fri_end = FRI_MIDNIGHT_WIB + SESSION_END;
        let sunday_noon = FRI_MIDNIGHT_WIB + 2 * 86_400 + 12 * 3600;
        assert_eq!(stale_before(sunday_noon), fri_end);
        let monday_seven = FRI_MIDNIGHT_WIB + 3 * 86_400 + 7 * 3600;
        assert_eq!(stale_before(monday_seven), fri_end);
        let fri_seven = FRI_MIDNIGHT_WIB + 7 * 3600;
        assert_eq!(stale_before(fri_seven), fri_end - 86_400);
    }

    #[test]
    fn gap_ranges() {
        assert_eq!(range_for_gap(0), "5d");
        assert_eq!(range_for_gap(9), "1mo");
        assert_eq!(range_for_gap(400), "1y");
    }

    #[test]
    fn parses_chart_and_overlays_last_price() {
        let v = json!({ "chart": { "error": null, "result": [{
            "meta": { "regularMarketPrice": 3050.0, "regularMarketTime": FRI_MIDNIGHT_WIB + 10 * 3600 },
            "timestamp": [FRI_MIDNIGHT_WIB - 86_400 + 9 * 3600, FRI_MIDNIGHT_WIB + 9 * 3600],
            "indicators": { "quote": [{
                "open": [2880.0, 2870.0], "high": [2900.0, 3060.0], "low": [2850.0, 2860.0],
                "close": [2860.0, null], "volume": [100, 200]
            }] }
        }] } });
        let q = parse_chart(&v).unwrap();
        assert_eq!(q.time, FRI_MIDNIGHT_WIB + 10 * 3600);
        assert_eq!(q.bars.len(), 2);
        assert_eq!(q.bars[0].date, "2026-12-17");
        assert_eq!(q.bars[1].date, "2026-12-18");
        assert_eq!(q.bars[1].close, 3050.0);
    }

    #[test]
    fn chart_error_is_reported() {
        let v = json!({ "chart": { "result": null, "error": { "code": "Not Found", "description": "No data found" } } });
        assert_eq!(parse_chart(&v).unwrap_err(), "No data found");
    }

    #[test]
    fn throttle_blocks_repeat_attempts() {
        let t = Throttle::default();
        assert!(t.try_acquire("BBRI"));
        assert!(!t.try_acquire("BBRI"));
        assert!(t.try_acquire("BBCA"));
    }
}
