//! Detail emiten: profil, fundamental, harga (diperbarui saat dibuka bila basi), harga wajar,
//! dan sentimen berita. Data pasar dari index `saham-idx-*`.
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::extract::Path;
use serde::Serialize;
use tokio::sync::OnceCell;

use super::*;
use crate::{
    quotes::{self, LIVE_INDEX},
    valuation::{self, Inputs, YearPoint},
};

const COMPANIES: &str = "saham-idx-companies";
pub(super) const SCREENER: &str = "saham-idx-screener";
const ANNUAL: &str = "saham-idx-fundamentals-annual";
const QUARTERLY: &str = "saham-idx-fundamentals-quarterly";
const DIVIDENDS: &str = "saham-idx-dividends";
pub(super) const PRICES: &str = "saham-idx-prices-daily";
/// Riwayat harga yang dikirim ke klien (dan dipakai band PER/PBV).
const PRICE_YEARS: u32 = 6;
const NEWS_DAYS: u32 = 90;

static LIVE_READY: OnceCell<()> = OnceCell::const_new();

/// Kolom urut daftar emiten: (nama parameter, field, arah).
pub(super) const SORTS: &[(&str, &str, &str)] = &[
    ("market_cap", "market_cap", "desc"),
    ("return_1y", "return_1y", "desc"),
    ("roe", "roe", "desc"),
    ("dividend_yield", "dividend_yield", "desc"),
    ("per", "per_ttm", "asc"),
    ("pbv", "pbv", "asc"),
];
pub(super) const LIST_FIELDS: &[&str] = &[
    "ticker",
    "name",
    "sector",
    "industry",
    "price",
    "market_cap",
    "per_ttm",
    "pbv",
    "roe",
    "dividend_yield",
    "return_1y",
    "snapshot_date",
];

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EmitenQuery {
    pub q: Option<String>,
    pub sector: Option<String>,
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

pub(super) fn norm_ticker(t: &str) -> Option<String> {
    let t = t.trim().to_ascii_uppercase();
    ((2..=6).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(t)
}

fn nonempty(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn list_body(q: &EmitenQuery) -> Result<(Value, u32, u32), ApiError> {
    let size = q.size.unwrap_or(25).clamp(1, 50);
    let page = q.page.unwrap_or(1).max(1);
    if (page - 1) * size > 1000 {
        return Err(ApiError::BadRequest("halaman terlalu jauh".into()));
    }
    let text = nonempty(&q.q);
    if text.is_some_and(|t| t.len() > 100) || nonempty(&q.sector).is_some_and(|s| s.len() > 64) {
        return Err(ApiError::BadRequest("parameter terlalu panjang".into()));
    }
    let sort_key = nonempty(&q.sort).unwrap_or("market_cap");
    let &(_, field, order) = SORTS
        .iter()
        .find(|s| s.0 == sort_key)
        .ok_or_else(|| ApiError::BadRequest("urutan tidak dikenal".into()))?;
    let must: Vec<Value> = text
        .map(|t| {
            vec![json!({ "bool": { "minimum_should_match": 1, "should": [
                { "prefix": { "ticker": t.to_ascii_uppercase() } },
                { "match": { "name": { "query": t, "operator": "and" } } }
            ] } })]
        })
        .unwrap_or_default();
    let sector_filter = nonempty(&q.sector)
        .map(|s| json!({ "term": { "sector": s } }))
        .unwrap_or_else(|| json!({ "match_all": {} }));
    let body = json!({
        "from": (page - 1) * size,
        "size": size,
        "query": { "bool": { "must": must } },
        // Sektor sebagai post_filter: daftar sektor tetap lengkap untuk pilihan filter.
        "post_filter": sector_filter,
        "sort": [
            { field: { "order": order, "missing": "_last" } },
            { "market_cap": { "order": "desc", "missing": "_last" } }
        ],
        "collapse": { "field": "ticker", "inner_hits": {
            "name": "latest", "size": 1,
            "sort": [{ "snapshot_date": "desc" }],
            "_source": LIST_FIELDS
        } },
        "_source": false,
        "aggs": {
            "sectors": { "terms": { "field": "sector", "size": 30 } },
            "matched": { "filter": sector_filter, "aggs": { "tickers": { "cardinality": { "field": "ticker" } } } }
        }
    });
    Ok((body, page, size))
}

/// GET /api/v1/emiten — daftar emiten dari screener (cari, filter sektor, urut).
pub async fn emiten_list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<EmitenQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_EMITEN)?;
    let (body, page, size) = list_body(&q)?;
    let res = state.es.search(SCREENER, &body).await?;
    let items: Vec<Value> = res
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .filter_map(|h| h.pointer("/inner_hits/latest/hits/hits/0/_source").cloned())
                .collect()
        })
        .unwrap_or_default();
    Ok(Json(json!({
        "total": res.pointer("/aggregations/matched/tickers/value").cloned().unwrap_or(json!(0)),
        "page": page,
        "size": size,
        "items": items,
        "sectors": buckets(&res, "sectors"),
    })))
}

fn by_ticker(ticker: &str, size: u32, sort: Value) -> Value {
    json!({ "size": size, "query": { "term": { "ticker": ticker } }, "sort": sort })
}

fn sources(v: &Value) -> Vec<Value> {
    v.pointer("/hits/hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .filter_map(|h| {
                    let mut s = h.get("_source")?.clone();
                    if let Some(o) = s.as_object_mut() {
                        for k in ["ingested_at", "fetched_at", "name", "sector", "industry"] {
                            o.remove(k);
                        }
                    }
                    Some(s)
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn closes(v: &Value) -> impl Iterator<Item = (String, f64)> + '_ {
    v.pointer("/hits/hits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|h| {
            let s = &h["_source"];
            Some((
                s["date"].as_str()?.get(0..10)?.to_string(),
                s["close"].as_f64().filter(|c| *c > 0.0)?,
            ))
        })
}

fn price_query(ticker: &str) -> Value {
    json!({
        "size": 2000,
        "query": { "bool": { "filter": [
            { "term": { "ticker": ticker } },
            { "range": { "date": { "gte": format!("now-{PRICE_YEARS}y/d") } } }
        ] } },
        "sort": [{ "date": "asc" }],
        "_source": ["date", "close"]
    })
}

fn news_query(ticker: &str) -> Value {
    json!({
        "size": 6,
        "track_total_hits": true,
        "query": { "bool": { "filter": [
            { "term": { "asset_tag.emiten": ticker } },
            { "term": { "quality.status": "pass" } },
            { "range": { "published_at": { "gte": format!("now-{NEWS_DAYS}d/d") } } }
        ] } },
        "sort": [{ "published_at": "desc" }],
        "_source": ["title", "url", "source", "published_at", "sentiment.label"],
        "aggs": { "sentiment": { "terms": { "field": "sentiment.label", "size": 3 } } }
    })
}

fn max_of(v: &Value, agg: &str) -> Option<f64> {
    v.pointer(&format!("/aggregations/{agg}/value"))
        .and_then(Value::as_f64)
}

fn max_date(v: &Value, agg: &str) -> Option<String> {
    v.pointer(&format!("/aggregations/{agg}/value_as_string"))
        .and_then(Value::as_str)
        .and_then(|s| s.get(0..10))
        .map(str::to_string)
}

fn days_between(from: &str, to: &str) -> i64 {
    let day = |s: &str| -> Option<i64> {
        let y: i64 = s.get(0..4)?.parse().ok()?;
        let m: i64 = s.get(5..7)?.parse().ok()?;
        let d: i64 = s.get(8..10)?.parse().ok()?;
        Some(y * 372 + m * 31 + d)
    };
    // Perkiraan cukup untuk memilih rentang ambil (bukan untuk akuntansi).
    match (day(from), day(to)) {
        (Some(a), Some(b)) => b - a,
        _ => i64::MAX,
    }
}

/// Status pembaruan harga untuk ditampilkan ke pengguna.
#[derive(Serialize)]
struct Refresh {
    /// `fresh` (tak perlu ambil) | `updated` | `failed` | `throttled`
    status: &'static str,
    /// Waktu data harga terakhir diambil dari Yahoo (epoch detik).
    fetched_at: Option<i64>,
    /// Waktu harga terakhir di bursa menurut Yahoo (epoch detik), bila baru diambil.
    market_time: Option<i64>,
    message: Option<String>,
}

async fn refresh_prices(
    state: &AppState,
    ticker: &str,
    last_fetched: Option<i64>,
    last_date: Option<&str>,
    now: i64,
) -> (Refresh, Vec<quotes::Bar>) {
    if last_fetched.is_some_and(|t| t >= quotes::stale_before(now)) {
        return (
            Refresh {
                market_time: None,
                status: "fresh",
                fetched_at: last_fetched,
                message: None,
            },
            vec![],
        );
    }
    if !state.quote_throttle.try_acquire(ticker) {
        return (
            Refresh {
                market_time: None,
                status: "throttled",
                fetched_at: last_fetched,
                message: Some("Baru saja dicoba; harga tersimpan dipakai".into()),
            },
            vec![],
        );
    }
    let today = quotes::wib_date(now);
    let range = quotes::range_for_gap(last_date.map_or(i64::MAX, |d| days_between(d, &today)));
    let quote = match quotes::fetch(&state.http, ticker, range).await {
        Ok(q) => q,
        Err(e) => {
            tracing::warn!(%ticker, error = %e, "ambil harga Yahoo gagal");
            return (
                Refresh {
                    market_time: None,
                    status: "failed",
                    fetched_at: last_fetched,
                    message: Some("Gagal mengambil harga terbaru; harga tersimpan dipakai".into()),
                },
                vec![],
            );
        }
    };
    let docs: Vec<(String, Value)> = quote
        .bars
        .iter()
        .map(|b| {
            (
                format!("{ticker}|{}", b.date),
                json!({
                    "ticker": ticker, "date": b.date, "open": b.open, "high": b.high,
                    "low": b.low, "close": b.close, "volume": b.volume,
                    "fetched_at": now, "source": "yahoo"
                }),
            )
        })
        .collect();
    let mapping = quotes::live_index_mapping();
    let saved = async {
        LIVE_READY
            .get_or_try_init(|| state.es.ensure_index(LIVE_INDEX, &mapping))
            .await?;
        state.es.bulk_index(LIVE_INDEX, &docs).await
    }
    .await;
    let message = saved.err().map(|e| {
        tracing::error!(%ticker, error = %e, "simpan harga live gagal");
        "Harga terbaru dipakai tetapi gagal disimpan".to_string()
    });
    (
        Refresh {
            status: "updated",
            fetched_at: Some(now),
            market_time: (quote.time > 0).then_some(quote.time),
            message,
        },
        quote.bars,
    )
}

fn f(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

fn valuation_inputs(
    price: f64,
    scr: &Value,
    industry: &str,
    annual: &[Value],
    series: &[(String, f64)],
) -> Inputs {
    Inputs {
        price,
        eps_ttm: f(scr, "eps_ttm"),
        bvps: f(scr, "bvps"),
        roe: f(scr, "roe").or_else(|| f(scr, "roe_ttm_calc")),
        dps_12m: f(scr, "dps_12m"),
        payout: f(scr, "payout_ratio"),
        is_bank: industry.starts_with("Banks"),
        annual: annual
            .iter()
            .filter_map(|a| {
                Some(YearPoint {
                    period_end: a["period_end"].as_str()?.to_string(),
                    eps: f(a, "eps"),
                    bvps: f(a, "bvps"),
                })
            })
            .collect(),
        monthly: valuation::month_ends(series),
    }
}

/// GET /api/v1/emiten/{ticker} — detail + analisis fundamental + harga wajar.
pub async fn emiten_detail(
    State(state): State<AppState>,
    user: AuthUser,
    Path(ticker): Path<String>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_EMITEN)?;
    let ticker = norm_ticker(&ticker).ok_or(ApiError::NotFound)?;
    Ok(Json(build_detail(&state, &ticker).await?))
}

/// Susun data detail emiten (memperbarui harga bila basi). Dipakai juga oleh analisis AI.
pub(super) async fn build_detail(state: &AppState, ticker: &str) -> Result<Value, ApiError> {
    let ticker = ticker.to_string();
    let state = state.clone();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);

    let meta = |idx_field: &str| {
        json!({
            "size": 0,
            "query": { "term": { "ticker": ticker } },
            "aggs": {
                "last_date": { "max": { "field": "date" } },
                "last_fetch": { "max": { "field": idx_field } }
            }
        })
    };
    let (company_q, live_q, daily_q) = (
        by_ticker(&ticker, 1, json!([])),
        meta("fetched_at"),
        meta("date"),
    );
    let (company, live_meta, daily_meta) = tokio::try_join!(
        state.es.search(COMPANIES, &company_q),
        state.es.search(LIVE_INDEX, &live_q),
        state.es.search(PRICES, &daily_q),
    )?;
    let company = company
        .pointer("/hits/hits/0/_source")
        .cloned()
        .ok_or(ApiError::NotFound)?;

    let last_fetched = max_of(&live_meta, "last_fetch").map(|ms| (ms / 1000.0) as i64);
    let last_date = [
        max_date(&live_meta, "last_date"),
        max_date(&daily_meta, "last_date"),
    ]
    .into_iter()
    .flatten()
    .max();
    let (refresh, fresh_bars) =
        refresh_prices(&state, &ticker, last_fetched, last_date.as_deref(), now).await;

    let screener_q = by_ticker(&ticker, 1, json!([{ "snapshot_date": "desc" }]));
    let annual_q = by_ticker(&ticker, 10, json!([{ "fiscal_year": "desc" }]));
    let quarterly_q = by_ticker(&ticker, 8, json!([{ "period_end": "desc" }]));
    let dividends_q = by_ticker(&ticker, 30, json!([{ "ex_date": "desc" }]));
    let (prices_q, news_q) = (price_query(&ticker), news_query(&ticker));
    let (screener, annual, quarterly, dividends, daily, live, news) = tokio::try_join!(
        state.es.search(SCREENER, &screener_q),
        state.es.search(ANNUAL, &annual_q),
        state.es.search(QUARTERLY, &quarterly_q),
        state.es.search(DIVIDENDS, &dividends_q),
        state.es.search(PRICES, &prices_q),
        state.es.search(LIVE_INDEX, &prices_q),
        state.es.search(NEWS_INDEX, &news_q),
    )?;

    // Seri harga: pipeline harian, ditimpa harga live tersimpan, lalu hasil ambil barusan.
    let mut merged: BTreeMap<String, f64> = closes(&daily).collect();
    merged.extend(closes(&live));
    merged.extend(fresh_bars.iter().map(|b| (b.date.clone(), b.close)));
    let series: Vec<(String, f64)> = merged.into_iter().collect();

    let screener = screener
        .pointer("/hits/hits/0/_source")
        .cloned()
        .unwrap_or(Value::Null);
    let mut annual = sources(&annual);
    annual.reverse();
    let mut quarterly = sources(&quarterly);
    quarterly.reverse();

    let last = series.last().cloned();
    let price = last
        .as_ref()
        .map(|l| l.1)
        .or_else(|| f(&screener, "price"))
        .unwrap_or(0.0);
    let prev_close = series.len().checked_sub(2).map(|i| series[i].1);
    let industry = company["industry"].as_str().unwrap_or_default();
    let valuation = valuation::evaluate(&valuation_inputs(
        price, &screener, industry, &annual, &series,
    ));

    let news_items: Vec<Value> = news
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .map(|h| {
                    let s = &h["_source"];
                    json!({
                        "id": h["_id"], "title": s["title"], "url": s["url"], "source": s["source"],
                        "published_at": s["published_at"],
                        "sentiment": s.pointer("/sentiment/label")
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(json!({
        "ticker": ticker,
        "company": company,
        "screener": screener,
        "quote": {
            "price": price,
            "date": last.map(|l| l.0),
            "prev_close": prev_close,
            "refresh": refresh,
        },
        "prices": series.iter().map(|(d, c)| json!([d, c])).collect::<Vec<_>>(),
        "annual": annual,
        "quarterly": quarterly,
        "dividends": sources(&dividends),
        "valuation": valuation,
        "news": {
            "days": NEWS_DAYS,
            "total": total(&news),
            "sentiment": sentiment_counts(&news),
            "items": news_items,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickers_are_normalised_and_validated() {
        assert_eq!(norm_ticker(" bbri "), Some("BBRI".into()));
        assert_eq!(norm_ticker("B"), None);
        assert_eq!(norm_ticker("BB-RI"), None);
        assert_eq!(norm_ticker("ABCDEFG"), None);
    }

    #[test]
    fn list_sort_is_whitelisted() {
        let bad = EmitenQuery {
            sort: Some("_script".into()),
            ..Default::default()
        };
        assert!(list_body(&bad).is_err());
        let (body, page, size) = list_body(&EmitenQuery {
            q: Some("bank".into()),
            sector: Some("Financial Services".into()),
            sort: Some("per".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!((page, size), (1, 25));
        assert_eq!(body["sort"][0]["per_ttm"]["order"], "asc");
        assert_eq!(body["post_filter"]["term"]["sector"], "Financial Services");
        assert_eq!(body["collapse"]["field"], "ticker");
    }

    #[test]
    fn day_gap_estimate() {
        assert_eq!(days_between("2026-12-11", "2026-12-20"), 9);
        assert!(days_between("2026-01-01", "2026-12-20") > 300);
        assert_eq!(days_between("bad", "2026-12-20"), i64::MAX);
    }

    #[test]
    fn bank_detection_from_industry() {
        let i = valuation_inputs(1.0, &Value::Null, "Banks - Regional", &[], &[]);
        assert!(i.is_bank);
        assert!(!valuation_inputs(1.0, &Value::Null, "Thermal Coal", &[], &[]).is_bank);
    }
}
