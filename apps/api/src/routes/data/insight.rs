//! Analisis naratif emiten oleh AI (LLM berformat OpenAI + fallback model) dari data yang
//! sama dengan halaman detail. Hasil disimpan di ES dan dipakai ulang sampai tanggal harga
//! berubah, jadi pemakaian model hemat dan tidak perlu penjadwal.
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::extract::Path;
use tokio::sync::OnceCell;

use super::*;
use crate::llm::LlmError;

const INSIGHT_INDEX: &str = "saham-idx-insights";
/// Naikkan bila prompt berubah agar analisis lama dibuat ulang.
const PROMPT_VERSION: &str = "v4";
/// Batas waktu seluruh percobaan model (route ini diberi timeout lebih longgar).
const LLM_BUDGET: Duration = Duration::from_secs(55);

static INSIGHT_READY: OnceCell<()> = OnceCell::const_new();

const SYSTEM: &str = "Anda menjelaskan kondisi saham Indonesia kepada investor pemula. Gunakan \
Bahasa Indonesia yang sederhana dan kalimat pendek. HANYA pakai data yang diberikan; jangan \
mengarang angka atau fakta. Jangan memberi rekomendasi beli/jual/tahan atau target harga sendiri. \
Bila memakai istilah (PER, PBV, ROE, margin of safety), jelaskan singkat dalam kurung saat pertama \
muncul. Format Markdown persis seperti ini:\n\
## Kesimpulan\n\
Satu atau dua kalimat: posisi harga dibanding harga wajar dan kondisi usaha secara umum.\n\
## Kelebihan\n\
- 2 sampai 3 poin singkat, masing-masing dengan satu angka pendukung.\n\
## Yang perlu diwaspadai\n\
- 2 sampai 3 poin singkat, masing-masing dengan satu angka pendukung.\n\
Letakkan tiap poin di bagian yang benar: harga di bawah harga wajar, PER/PBV di bawah median \
historis, laba naik, dan dividen tinggi adalah kelebihan; harga turun, laba turun, utang tinggi, \
dan berita negatif dominan adalah hal yang perlu diwaspadai. Pakai kata 'di bawah/di atas harga \
wajar', bukan 'murah/mahal'. Total paling banyak 130 kata. Tanpa tabel, tanpa pembuka atau \
penutup lain.";

#[derive(Debug, Default, Deserialize)]
pub struct InsightQuery {
    /// `1` = buat ulang walau sudah ada analisis untuk tanggal harga ini.
    pub refresh: Option<String>,
}

fn insight_mapping() -> Value {
    json!({
        "settings": { "number_of_replicas": 0 },
        "mappings": { "properties": {
            "ticker": { "type": "keyword" },
            "content": { "type": "text", "index": false },
            "model": { "type": "keyword" },
            "generated_at": { "type": "date", "format": "epoch_second" },
            "data_date": { "type": "date", "format": "yyyy-MM-dd" },
            "price": { "type": "double" },
            "fair": { "type": "double" },
            "prompt_version": { "type": "keyword" }
        } }
    })
}

// ---- format angka untuk prompt (gaya Indonesia) ----

fn group(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn dec(x: f64, places: usize) -> String {
    format!("{x:.places$}").replace('.', ",")
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

/// Harga per saham: "Rp3.040" (pecahan untuk harga < 100).
pub(super) fn rp(v: &Value) -> String {
    match num(v) {
        Some(x) if x.abs() < 100.0 => format!("Rp{}", dec(x, 2)),
        Some(x) => format!("Rp{}", group(x.round() as i64)),
        None => "n/a".into(),
    }
}

/// Nilai besar: "Rp186,9 T".
pub(super) fn rp_big(v: &Value) -> String {
    let Some(x) = num(v) else {
        return "n/a".into();
    };
    let a = x.abs();
    let (d, u) = if a >= 1e12 {
        (1e12, " T")
    } else if a >= 1e9 {
        (1e9, " M")
    } else if a >= 1e6 {
        (1e6, " jt")
    } else {
        (1.0, "")
    };
    format!("{}Rp{}{u}", if x < 0.0 { "-" } else { "" }, dec(a / d, 1))
}

pub(super) fn pct(v: &Value) -> String {
    num(v).map_or("n/a".into(), |x| format!("{}%", dec(x * 100.0, 1)))
}

pub(super) fn mult(v: &Value) -> String {
    num(v).map_or("n/a".into(), |x| format!("{}x", dec(x, 2)))
}

fn quarter(s: &str) -> String {
    let m: u32 = s.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(0);
    format!("Q{} {}", m.div_ceil(3), s.get(0..4).unwrap_or("?"))
}

/// Ringkas data detail menjadi teks untuk model (hanya data yang tampil di halaman).
pub fn build_prompt(d: &Value) -> String {
    let c = &d["company"];
    let s = &d["screener"];
    let q = &d["quote"];
    let v = &d["valuation"];
    let is_bank = c["industry"].as_str().unwrap_or("").starts_with("Banks");
    let mut o = String::new();
    let mut line = |t: String| {
        o.push_str(&t);
        o.push('\n');
    };

    line(format!(
        "EMITEN: {} — {}; sektor {} / {}{}; mata uang laporan {} (angka sudah dalam IDR)",
        d["ticker"].as_str().unwrap_or("?"),
        c["name"].as_str().unwrap_or("?"),
        c["sector"].as_str().unwrap_or("n/a"),
        c["industry"].as_str().unwrap_or("n/a"),
        if is_bank {
            " (bank: margin kotor, DER, current ratio tidak relevan)"
        } else {
            ""
        },
        c["report_currency"].as_str().unwrap_or("IDR"),
    ));
    line(format!(
        "HARGA: {} per {}; penutupan sebelumnya {}; 52 minggu tertinggi {} terendah {}; return 1 thn {}, 3 thn {}; market cap {}",
        rp(&q["price"]),
        q["date"].as_str().unwrap_or("n/a"),
        rp(&q["prev_close"]),
        rp(&s["high_52w"]),
        rp(&s["low_52w"]),
        pct(&s["return_1y"]),
        pct(&s["return_3y"]),
        rp_big(&s["market_cap"]),
    ));
    line(format!(
        "HARGA WAJAR (nilai tengah {} metode): {}; rentang metode {}–{}; margin of safety {}; status {}; asumsi biaya ekuitas {}, pertumbuhan {}",
        v["methods_used"],
        rp(&v["fair"]),
        rp(&v["low"]),
        rp(&v["high"]),
        pct(&v["margin_of_safety"]),
        v["verdict"].as_str().unwrap_or("n/a").replace('_', " "),
        pct(&v["assumptions"]["cost_of_equity"]),
        pct(&v["assumptions"]["growth"]),
    ));
    for m in v["methods"].as_array().into_iter().flatten() {
        let name = m["name"].as_str().unwrap_or("?");
        // Hemat token: catatan rumus tidak dikirim; metode yang tak terpakai cukup disebut.
        line(match num(&m["value"]) {
            Some(_) => format!("- {name}: {}", rp(&m["value"])),
            None => format!("- {name}: tidak dipakai"),
        });
    }
    if num(&s["target_price_mean"]).is_some() {
        line(format!(
            "TARGET ANALIS (pembanding, bukan hitungan kami): {} dari {} analis, rekomendasi {}",
            rp(&s["target_price_mean"]),
            num(&s["analyst_count"]).map_or("?".into(), |n| (n as i64).to_string()),
            s["recommendation"].as_str().unwrap_or("n/a"),
        ));
    }
    line(format!(
        "PER SAHAM TTM: EPS {}, BVPS {}, DPS 12 bln {}\nRASIO TTM: PER {}, PBV {}, ROE {}, margin bersih {}, DER {}, current ratio {}, pendapatan YoY {}, laba YoY {}",
        rp(&s["eps_ttm"]),
        rp(&s["bvps"]),
        rp(&s["dps_12m"]),
        mult(&s["per_ttm"]),
        mult(&s["pbv"]),
        pct(&s["roe"]),
        pct(&s["net_margin"]),
        mult(&s["der"]),
        mult(&s["current_ratio"]),
        pct(&s["revenue_growth_yoy"]),
        pct(&s["earnings_growth_yoy"]),
    ));
    line("KINERJA TAHUNAN (pendapatan, laba bersih + YoY, ROE, DER):".into());
    let annual = d["annual"].as_array().cloned().unwrap_or_default();
    for a in annual.iter().skip(annual.len().saturating_sub(4)) {
        line(format!(
            "- {}: {}, {} ({}), {}, {}",
            a["fiscal_year"],
            rp_big(&a["revenue"]),
            rp_big(&a["net_income"]),
            pct(&a["net_income_yoy"]),
            pct(&a["roe"]),
            mult(&a["der"]),
        ));
    }
    let quarters = d["quarterly"].as_array().cloned().unwrap_or_default();
    line("KINERJA KUARTALAN (terbaru di akhir):".into());
    for a in quarters.iter().skip(quarters.len().saturating_sub(2)) {
        line(format!(
            "- {}: pendapatan {}, laba bersih {} (YoY {}), ROE TTM {}",
            quarter(a["period_end"].as_str().unwrap_or("")),
            rp_big(&a["revenue"]),
            rp_big(&a["net_income"]),
            pct(&a["net_income_yoy"]),
            pct(&a["roe_ttm"]),
        ));
    }
    line(format!(
        "DIVIDEN: yield {}, rata-rata 5 thn {}, DPS 12 bln {}, payout {}; riwayat terbaru:",
        pct(&s["dividend_yield"]),
        pct(&s["dividend_yield_5y_avg"]),
        rp(&s["dps_12m"]),
        pct(&s["payout_ratio"]),
    ));
    let divs = d["dividends"].as_array().cloned().unwrap_or_default();
    if divs.is_empty() {
        line("- tidak ada riwayat dividen".into());
    }
    for dv in divs.iter().take(3) {
        line(format!(
            "- {}: {} (yield {})",
            dv["ex_date"].as_str().unwrap_or("?"),
            rp(&dv["dividend_per_share"]),
            pct(&dv["yield"]),
        ));
    }
    let n = &d["news"];
    line(format!(
        "BERITA {} HARI: {} berita; positif {}, netral {}, negatif {}. Judul terbaru:",
        n["days"], n["total"], n["sentiment"]["pos"], n["sentiment"]["neu"], n["sentiment"]["neg"],
    ));
    for it in n["items"].as_array().into_iter().flatten().take(4) {
        line(format!(
            "- [{}] {} ({})",
            it["sentiment"].as_str().unwrap_or("?"),
            it["title"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(90)
                .collect::<String>(),
            it["source"].as_str().unwrap_or(""),
        ));
    }
    o
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn cached_json(c: &Value, status: &str) -> Value {
    json!({
        "status": status,
        "content": c["content"],
        "model": c["model"],
        "generated_at": c["generated_at"],
        "data_date": c["data_date"],
    })
}

/// GET /api/v1/emiten/{ticker}/insight[?refresh=1] — selalu 200 dengan `status`:
/// `cached` | `generated` | `failed` | `busy` | `disabled`.
pub async fn emiten_insight(
    State(state): State<AppState>,
    user: AuthUser,
    Path(ticker): Path<String>,
    Query(q): Query<InsightQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_EMITEN)?;
    let ticker = emiten::norm_ticker(&ticker).ok_or(ApiError::NotFound)?;
    if !state.llm.enabled() {
        return Ok(Json(json!({
            "status": "disabled",
            "message": "Analisis AI belum aktif (LLM_KEY/LLM_MODEL kosong)."
        })));
    }
    let detail = emiten::build_detail(&state, &ticker).await?;
    let data_date = detail
        .pointer("/quote/date")
        .cloned()
        .unwrap_or(Value::Null);

    let cached = state
        .es
        .search(
            INSIGHT_INDEX,
            &json!({ "size": 1, "query": { "ids": { "values": [ticker] } } }),
        )
        .await?
        .pointer("/hits/hits/0/_source")
        .cloned();
    let force = q
        .refresh
        .as_deref()
        .is_some_and(|r| r == "1" || r == "true");
    if let Some(c) = cached
        .as_ref()
        .filter(|c| !force && c["prompt_version"] == PROMPT_VERSION && c["data_date"] == data_date)
    {
        return Ok(Json(cached_json(c, "cached")));
    }
    // Satu pembuatan per ticker per 5 menit (juga mencegah dua tab membuat bersamaan).
    if !state.insight_throttle.try_acquire(&ticker) {
        return Ok(Json(match cached.as_ref() {
            Some(c) => {
                let mut out = cached_json(c, "cached");
                out["stale"] = json!(true);
                out["message"] =
                    json!("Analisis baru sedang/baru saja dibuat; coba lagi beberapa menit lagi.");
                out
            }
            None => json!({
                "status": "busy",
                "message": "Analisis sedang dibuat; muat ulang halaman sebentar lagi."
            }),
        }));
    }

    let prompt = build_prompt(&detail);
    let started = Instant::now();
    let result = state
        .llm
        .complete(SYSTEM, &prompt, started + LLM_BUDGET)
        .await;
    let fallback = |message: String| {
        let mut out = cached
            .as_ref()
            .map(|c| {
                let mut o = cached_json(c, "failed");
                o["stale"] = json!(true);
                o
            })
            .unwrap_or_else(|| json!({ "status": "failed" }));
        out["message"] = json!(message);
        out
    };
    let done = match result {
        Ok(c) => c,
        Err(LlmError::Exhausted(attempts)) => {
            tracing::warn!(%ticker, ?attempts, "semua model LLM gagal");
            return Ok(Json(fallback(format!(
                "Semua model AI sedang sibuk ({} dicoba). Coba lagi beberapa menit lagi.",
                attempts.len()
            ))));
        }
        Err(LlmError::Auth(code)) => {
            tracing::error!(%ticker, code, "key LLM ditolak");
            return Ok(Json(fallback("Key LLM ditolak; periksa LLM_KEY.".into())));
        }
        Err(LlmError::DailyLimit(reset)) => {
            return Ok(Json(fallback(crate::llm::daily_limit_message(reset))));
        }
        Err(LlmError::NotConfigured) => {
            return Ok(Json(json!({ "status": "disabled" })));
        }
    };
    tracing::info!(
        %ticker,
        model = %done.model,
        failed_before = done.attempts.len(),
        ms = started.elapsed().as_millis() as u64,
        "analisis AI dibuat"
    );
    let doc = json!({
        "ticker": ticker,
        "content": done.content,
        "model": done.model,
        "generated_at": now_secs(),
        "data_date": data_date,
        "price": detail.pointer("/quote/price"),
        "fair": detail.pointer("/valuation/fair"),
        "prompt_version": PROMPT_VERSION,
    });
    let mapping = insight_mapping();
    let saved = async {
        INSIGHT_READY
            .get_or_try_init(|| state.es.ensure_index(INSIGHT_INDEX, &mapping))
            .await?;
        state
            .es
            .bulk_index(INSIGHT_INDEX, &[(ticker.clone(), doc.clone())])
            .await
    }
    .await;
    if let Err(e) = saved {
        tracing::error!(%ticker, error = %e, "simpan analisis AI gagal");
    }
    let mut out = cached_json(&doc, "generated");
    out["attempts"] = json!(done.attempts);
    Ok(Json(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indonesian_number_formats() {
        assert_eq!(group(3040), "3.040");
        assert_eq!(group(-1_234_567), "-1.234.567");
        assert_eq!(rp(&json!(3040.0)), "Rp3.040");
        assert_eq!(rp(&json!(24.5)), "Rp24,50");
        assert_eq!(rp_big(&json!(186_876_558_000_000.0)), "Rp186,9 T");
        assert_eq!(rp_big(&json!(-2.5e9)), "-Rp2,5 M");
        assert_eq!(pct(&json!(0.187)), "18,7%");
        assert_eq!(mult(&json!(6.87)), "6,87x");
        assert_eq!(pct(&Value::Null), "n/a");
        assert_eq!(quarter("2026-09-30"), "Q3 2026");
    }

    #[test]
    fn prompt_contains_page_data() {
        let d = json!({
            "ticker": "BBRI",
            "company": { "name": "Bank Rakyat", "sector": "Financial Services", "industry": "Banks - Regional", "report_currency": "IDR" },
            "screener": { "eps_ttm": 422.0, "bvps": 2249.0, "per_ttm": 6.87, "roe": 0.187, "target_price_mean": 3381.8, "analyst_count": 22.0, "recommendation": "buy" },
            "quote": { "price": 3040.0, "date": "2026-12-18", "prev_close": 2860.0 },
            "valuation": { "fair": 4532.5, "low": 4394.0, "high": 4691.0, "margin_of_safety": 0.33, "verdict": "murah", "methods_used": 5,
                "assumptions": { "cost_of_equity": 0.11, "growth": 0.034 },
                "methods": [ { "name": "Graham Number", "value": 4621.0, "note": "√(22,5 × EPS × BVPS)" },
                             { "name": "Band PER", "value": null, "note": "riwayat kurang" } ] },
            "annual": [ { "fiscal_year": 2025, "revenue": 1.868e14, "net_income": 5.66e13, "net_income_yoy": -0.055, "net_interest_income": 1.37e14 } ],
            "quarterly": [ { "period_end": "2026-09-30", "revenue": 4.7e13, "net_income": 1.4e13 } ],
            "dividends": [ { "ex_date": "2026-04-21", "dividend_per_share": 209.0, "yield": 0.064 } ],
            "news": { "days": 90, "total": 525, "sentiment": { "pos": 264, "neu": 126, "neg": 135 },
                      "items": [ { "sentiment": "pos", "title": "BRI tebar dividen", "source": "kontan" } ] }
        });
        let p = build_prompt(&d);
        for needle in [
            "BBRI — Bank Rakyat",
            "(bank:",
            "HARGA: Rp3.040 per 2026-12-18",
            "Rp4.533",
            "status murah",
            "- Graham Number: Rp4.621",
            "- Band PER: tidak dipakai",
            "TARGET ANALIS (pembanding, bukan hitungan kami): Rp3.382 dari 22 analis",
            "PER SAHAM TTM: EPS Rp422, BVPS Rp2.249",
            "PER 6,87x",
            "ROE 18,7%",
            "- 2025: Rp186,8 T, Rp56,6 T (-5,5%)",
            "- Q3 2026: pendapatan Rp47,0 T",
            "- 2026-04-21: Rp209 (yield 6,4%)",
            "525 berita; positif 264",
            "- [pos] BRI tebar dividen (kontan)",
        ] {
            assert!(p.contains(needle), "tidak ada {needle:?} di:\n{p}");
        }
    }
}
