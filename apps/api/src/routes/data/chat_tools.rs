//! Alat data untuk chatbot. Model AI hanya memilih alat + argumen; query ES disusun di sini
//! dari argumen yang sudah divalidasi (whitelist + batas), lalu hasilnya jadi blok tampilan
//! (angka, grafik, tabel) dan ringkasan teks untuk ditulis ulang oleh model.
use std::collections::BTreeMap;

use super::*;
use super::{
    emiten::{self, LIST_FIELDS, PRICES, SCREENER, SORTS},
    finance,
    insight::{mult, pct, rp, rp_big},
};
use crate::quotes::LIVE_INDEX;
use serde::Serialize;

/// Daftar alat + skema datanya untuk prompt perencana (ringkas: hemat token).
/// Format data: kunci[dimensi; ukuran]. `%` = pecahan persen, `Rp` = rupiah.
pub const TOOL_SPEC: &str = "\
news_trend{query?,days?,source?} berita online → daily[date;count,pos,neu,neg,pos_share%,neg_share%,net%] sentiment[label;count,share%] sources[source;count,pos,neu,neg,pos_share%,neg_share%,net%] samples[title,source,date,sentiment]
social_trend{query?,days?,platform?:twitter|threads|instagram} media sosial → sama dgn news_trend (sources=platform)
top_entities{kind:person|organization|location|emiten,days?,query?,scope?:all|news|social} → entities[name;count,pos,neu,neg,pos_share%,neg_share%,net%]
stock_detail{ticker} → price[date;close Rp,fair Rp] annual[year;revenue Rp,net_income Rp,eps Rp,roe%,net_margin%,der x] quarterly[quarter;revenue,net_income,net_income_yoy%,roe_ttm%] methods[method;value Rp,price Rp] dividends[ex_date;dps Rp,yield%] ratios[metric,value]
stock_compare{tickers:2-5} → index[date;<TICKER> per kode, awal=100] ratios[ticker,name;price,market_cap,per_ttm x,pbv x,roe%,dividend_yield%,return_1y%]
stock_screener{sector?,industry?(awalan Inggris: Banks, Thermal Coal, Telecom Services…),sort?:market_cap|return_1y|roe|dividend_yield|per|pbv,limit?:5-20,min_roe_pct?,max_per?,max_pbv?,min_yield_pct?} → stocks[ticker,name;kolom sama dgn ratios]
finance_mentions{class?:saham|komoditas|forex|obligasi|crypto,days?} → emiten[key;count,pos,neu,neg,net%] komoditas[key;sama] classes[class;count]";

/// Kunci dataset per alat, sesuai urutan dataset yang dikembalikan `run`.
pub fn dataset_keys(tool: &Tool) -> &'static [&'static str] {
    match tool {
        Tool::NewsTrend { .. } | Tool::SocialTrend { .. } => {
            &["daily", "sentiment", "sources", "samples"]
        }
        Tool::TopEntities { .. } => &["entities"],
        Tool::StockDetail { .. } => &[
            "price",
            "annual",
            "quarterly",
            "methods",
            "dividends",
            "ratios",
        ],
        Tool::StockCompare { .. } => &["index", "ratios"],
        Tool::StockScreener { .. } => &["stocks"],
        Tool::FinanceMentions { .. } => &["emiten", "komoditas", "classes"],
    }
}

/// Sektor screener (nama Inggris dari sumber data).
pub const SECTORS: &[&str] = &[
    "Basic Materials",
    "Communication Services",
    "Consumer Cyclical",
    "Consumer Defensive",
    "Energy",
    "Financial Services",
    "Healthcare",
    "Industrials",
    "Real Estate",
    "Technology",
    "Utilities",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "name", content = "args", rename_all = "snake_case")]
pub enum Tool {
    NewsTrend {
        query: Option<String>,
        days: u32,
        source: Option<String>,
    },
    SocialTrend {
        query: Option<String>,
        days: u32,
        platform: Option<String>,
    },
    TopEntities {
        kind: String,
        days: u32,
        query: Option<String>,
        scope: String,
    },
    StockDetail {
        ticker: String,
    },
    StockCompare {
        tickers: Vec<String>,
    },
    StockScreener {
        sector: Option<String>,
        industry: Option<String>,
        sort: String,
        limit: u32,
        min_roe: Option<f64>,
        max_per: Option<f64>,
        max_pbv: Option<f64>,
        min_yield: Option<f64>,
    },
    FinanceMentions {
        class: Option<String>,
        days: u32,
    },
}

// ---------- validasi argumen ----------

fn arg_str(a: &Value, k: &str, max: usize) -> Option<String> {
    let s = a
        .get(k)?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!s.is_empty()).then(|| s.chars().take(max).collect())
}

fn arg_num(a: &Value, k: &str) -> Option<f64> {
    let v = a.get(k)?;
    v.as_f64()
        .or_else(|| {
            v.as_str()?
                .trim()
                .trim_end_matches('%')
                .replace(',', ".")
                .parse()
                .ok()
        })
        .filter(|x| x.is_finite())
}

fn arg_days(a: &Value) -> u32 {
    arg_num(a, "days").map_or(30, |d| (d.round() as i64).clamp(1, 90) as u32)
}

fn slug(s: Option<String>) -> Option<String> {
    s.map(|s| s.to_ascii_lowercase()).filter(|s| {
        s.len() <= 64
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
    })
}

fn ticker_of(v: &Value) -> Option<String> {
    emiten::norm_ticker(
        v.as_str()?
            .trim()
            .to_ascii_uppercase()
            .trim_end_matches(".JK"),
    )
}

/// Ubah satu entri rencana model menjadi alat yang valid; `None` bila tak dikenal/tidak valid.
pub fn parse_tool(v: &Value) -> Option<Tool> {
    let name = v.get("name")?.as_str()?;
    let empty = json!({});
    let a = v.get("args").filter(|a| a.is_object()).unwrap_or(&empty);
    let query = arg_str(a, "query", 80);
    Some(match name {
        "news_trend" => Tool::NewsTrend {
            query,
            days: arg_days(a),
            source: slug(arg_str(a, "source", 64)),
        },
        "social_trend" => Tool::SocialTrend {
            query,
            days: arg_days(a),
            platform: slug(arg_str(a, "platform", 16))
                .filter(|p| matches!(p.as_str(), "twitter" | "threads" | "instagram")),
        },
        "top_entities" => {
            let kind = arg_str(a, "kind", 16)?.to_ascii_lowercase();
            if !matches!(
                kind.as_str(),
                "person" | "organization" | "location" | "emiten"
            ) {
                return None;
            }
            let scope = arg_str(a, "scope", 8)
                .filter(|s| matches!(s.as_str(), "all" | "news" | "social"))
                .unwrap_or_else(|| "all".into());
            Tool::TopEntities {
                kind,
                days: arg_days(a),
                query,
                scope,
            }
        }
        "stock_detail" => Tool::StockDetail {
            ticker: ticker_of(a.get("ticker")?)?,
        },
        "stock_compare" => {
            let mut tickers: Vec<String> = a
                .get("tickers")?
                .as_array()?
                .iter()
                .filter_map(ticker_of)
                .collect();
            tickers.dedup();
            tickers.truncate(5);
            if tickers.len() < 2 {
                return None;
            }
            Tool::StockCompare { tickers }
        }
        "stock_screener" => Tool::StockScreener {
            sector: arg_str(a, "sector", 40).and_then(|s| {
                SECTORS
                    .iter()
                    .find(|x| x.eq_ignore_ascii_case(&s))
                    .map(|x| x.to_string())
            }),
            industry: arg_str(a, "industry", 40).filter(|s| {
                s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || " &-,".contains(c))
            }),
            sort: arg_str(a, "sort", 20)
                .filter(|s| SORTS.iter().any(|x| x.0 == s))
                .unwrap_or_else(|| "market_cap".into()),
            limit: arg_num(a, "limit").map_or(10, |l| (l as i64).clamp(5, 20) as u32),
            min_roe: arg_num(a, "min_roe_pct").map(|x| x / 100.0),
            max_per: arg_num(a, "max_per").filter(|x| *x > 0.0),
            max_pbv: arg_num(a, "max_pbv").filter(|x| *x > 0.0),
            min_yield: arg_num(a, "min_yield_pct").map(|x| x / 100.0),
        },
        "finance_mentions" => Tool::FinanceMentions {
            class: arg_str(a, "class", 12)
                .map(|c| c.to_ascii_lowercase())
                .filter(|c| finance::ASSET_CLASSES.contains(&c.as_str())),
            days: arg_days(a),
        },
        _ => return None,
    })
}

// ---------- dataset ----------

/// Kolom dataset. `measure` = angka yang bisa digambar; selain itu dimensi (label/tanggal/teks).
/// Format: text|int|idr|idr_big|pct|mult|date|sentiment|ticker.
#[derive(Debug, Clone)]
pub struct Col {
    pub key: &'static str,
    pub label: String,
    pub format: &'static str,
    pub measure: bool,
}

fn dim(key: &'static str, label: &str, format: &'static str) -> Col {
    Col {
        key,
        label: label.into(),
        format,
        measure: false,
    }
}

fn measure(key: &'static str, label: &str, format: &'static str) -> Col {
    Col {
        key,
        label: label.into(),
        format,
        measure: true,
    }
}

/// Data mentah hasil alat; visual dipilih belakangan (oleh model, lalu divalidasi).
#[derive(Debug, Clone)]
pub struct Dataset {
    pub id: String,
    pub title: String,
    pub cols: Vec<Col>,
    pub rows: Vec<Value>,
}

impl Dataset {
    fn new(title: impl Into<String>, cols: Vec<Col>, rows: Vec<Value>) -> Self {
        Self {
            id: String::new(),
            title: title.into(),
            cols,
            rows,
        }
    }

    pub fn col(&self, key: &str) -> Option<&Col> {
        self.cols.iter().find(|c| c.key == key)
    }
}

pub struct ToolOutput {
    /// Blok tetap: angka ringkas (stats), tautan, pesan.
    pub blocks: Vec<Value>,
    pub datasets: Vec<Dataset>,
    /// Ringkasan hasil untuk model penulis jawaban.
    pub summary: String,
}

fn stats(items: Vec<(&str, Value, &str)>) -> Value {
    json!({
        "type": "stats",
        "items": items.into_iter().map(|(l, v, f)| json!({ "label": l, "value": v, "format": f })).collect::<Vec<_>>(),
    })
}

fn text_block(content: String) -> Value {
    json!({ "type": "text", "content": content })
}

fn share(counts: &Value, k: &str) -> Option<f64> {
    let t: u64 = ["pos", "neu", "neg"]
        .iter()
        .filter_map(|x| counts[*x].as_u64())
        .sum();
    (t > 0).then(|| counts[k].as_u64().unwrap_or(0) as f64 / t as f64)
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

/// Ambil satu dari tiap `step` titik (+ titik terakhir) agar grafik ringan.
pub fn thin<T: Clone>(pts: &[T], max: usize) -> Vec<T> {
    if pts.len() <= max {
        return pts.to_vec();
    }
    let step = pts.len().div_ceil(max);
    let mut out: Vec<T> = pts.iter().step_by(step).cloned().collect();
    if !(pts.len() - 1).is_multiple_of(step) {
        out.push(pts[pts.len() - 1].clone());
    }
    out
}

/// Sub-agregasi sentimen untuk tiap bucket.
fn sentiment_sub() -> Value {
    json!({ "s": { "terms": { "field": "sentiment.label", "size": 3 } } })
}

/// Bucket mentah ES (dengan sub-agregasi).
fn raw_buckets<'a>(res: &'a Value, agg: &str) -> impl Iterator<Item = &'a Value> {
    res.pointer(&format!("/aggregations/{agg}/buckets"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn bucket_key(b: &Value) -> String {
    b.get("key_as_string")
        .or_else(|| b.get("key"))
        .map(|k| k.as_str().map_or_else(|| k.to_string(), String::from))
        .unwrap_or_default()
}

/// `{pos, neu, neg}` dari sub-agregasi `s`.
fn sub_sentiment(b: &Value) -> (u64, u64, u64) {
    let mut out = (0, 0, 0);
    for s in b
        .pointer("/s/buckets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let c = s["doc_count"].as_u64().unwrap_or(0);
        match s["key"].as_str() {
            Some("pos") => out.0 = c,
            Some("neu") => out.1 = c,
            Some("neg") => out.2 = c,
            _ => {}
        }
    }
    out
}

/// Baris kategori + jumlah + rincian sentimen (jumlah & pangsa).
fn sentiment_row(key_name: &str, key: String, count: u64, (p, n, g): (u64, u64, u64)) -> Value {
    let lab = p + n + g;
    let frac = |x: u64| (lab > 0).then(|| x as f64 / lab as f64);
    let mut row = json!({
        "count": count, "pos": p, "neu": n, "neg": g,
        "pos_share": frac(p), "neg_share": frac(g),
        "net": (lab > 0).then(|| (p as f64 - g as f64) / lab as f64),
    });
    row[key_name] = json!(key);
    row
}

fn sentiment_cols(unit: &str) -> Vec<Col> {
    vec![
        measure("count", &format!("Jumlah {unit}"), "int"),
        measure("pos", "Positif", "int"),
        measure("neu", "Netral", "int"),
        measure("neg", "Negatif", "int"),
        measure("pos_share", "% positif", "pct"),
        measure("neg_share", "% negatif", "pct"),
        measure("net", "Net sentimen", "pct"),
    ]
}

fn list_line(rows: &[Value], key: &str, n: usize) -> String {
    rows.iter()
        .take(n)
        .map(|r| {
            let mut s = format!("{} ({}", r[key].as_str().unwrap_or("?"), r["count"]);
            if r["net"].is_number() {
                s.push_str(&format!(", net sentimen {}", pct(&r["net"])));
            }
            s.push(')');
            s
        })
        .collect::<Vec<_>>()
        .join(", ")
}

// ---------- eksekusi alat ----------

pub async fn run(state: &AppState, tool: &Tool) -> ToolOutput {
    let res = match tool {
        Tool::NewsTrend {
            query,
            days,
            source,
        } => trend(state, Kind::News, query.clone(), *days, source.clone()).await,
        Tool::SocialTrend {
            query,
            days,
            platform,
        } => trend(state, Kind::Social, query.clone(), *days, platform.clone()).await,
        Tool::TopEntities {
            kind,
            days,
            query,
            scope,
        } => top_entities(state, kind, *days, query.clone(), scope).await,
        Tool::StockDetail { ticker } => stock_detail(state, ticker).await,
        Tool::StockCompare { tickers } => stock_compare(state, tickers).await,
        Tool::StockScreener { .. } => stock_screener(state, tool).await,
        Tool::FinanceMentions { class, days } => {
            finance_mentions(state, class.clone(), *days).await
        }
    };
    res.unwrap_or_else(|e| {
        let msg = match e {
            ApiError::NotFound => "Data tidak ditemukan.".to_string(),
            ApiError::BadRequest(m) => m,
            other => {
                tracing::warn!(?tool, error = %other, "alat chatbot gagal");
                "Data tidak dapat dimuat saat ini.".to_string()
            }
        };
        ToolOutput {
            blocks: vec![text_block(msg.clone())],
            datasets: vec![],
            summary: format!("(gagal: {msg})"),
        }
    })
}

async fn trend(
    state: &AppState,
    kind: Kind,
    query: Option<String>,
    days: u32,
    source: Option<String>,
) -> Result<ToolOutput, ApiError> {
    let q = DataQuery {
        days: Some(days),
        q: query.clone(),
        source: source.clone(),
        ..Default::default()
    };
    q.validate()?;
    let mut body = summary_body(&q, kind, true);
    body["aggs"]["volume"]["aggs"] = sentiment_sub();
    body["aggs"]["sources"]["aggs"] = sentiment_sub();
    body["size"] = json!(10);
    body["sort"] = json!([{ "published_at": "desc" }]);
    body["_source"] = match kind {
        Kind::News => json!(["title", "url", "source", "published_at", "sentiment.label"]),
        Kind::Social => json!([
            "platform",
            "author_username",
            "url",
            "published_at",
            "sentiment.label",
            "text"
        ]),
    };
    let res = state.es.search(kind.index(), &body).await?;
    let total_n = total(&res);
    let sentiment = sentiment_counts(&res);
    let (what, unit, src_label) = match kind {
        Kind::News => ("Berita", "berita", "Sumber"),
        Kind::Social => ("Posting", "posting", "Platform"),
    };
    let daily: Vec<Value> = raw_buckets(&res, "volume")
        .map(|b| {
            sentiment_row(
                "date",
                bucket_key(b),
                b["doc_count"].as_u64().unwrap_or(0),
                sub_sentiment(b),
            )
        })
        .collect();
    let sources: Vec<Value> = raw_buckets(&res, "sources")
        .map(|b| {
            sentiment_row(
                "source",
                bucket_key(b),
                b["doc_count"].as_u64().unwrap_or(0),
                sub_sentiment(b),
            )
        })
        .collect();
    let samples: Vec<Value> = res
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|h| {
            let s = &h["_source"];
            match kind {
                Kind::News => json!({
                    "title": s["title"], "url": s["url"], "source": s["source"],
                    "date": s["published_at"], "sentiment": s.pointer("/sentiment/label"),
                }),
                Kind::Social => json!({
                    "title": snippet(s["text"].as_str().unwrap_or_default(), 160),
                    "url": s["url"],
                    "source": format!("{} · @{}", s["platform"].as_str().unwrap_or("?"), s["author_username"].as_str().unwrap_or("?")),
                    "date": s["published_at"], "sentiment": s.pointer("/sentiment/label"),
                }),
            }
        })
        .collect();
    let sentiment_rows: Vec<Value> = [("Positif", "pos"), ("Netral", "neu"), ("Negatif", "neg")]
        .iter()
        .map(|(l, k)| json!({ "label": l, "sentiment": k, "count": sentiment[*k], "share": share(&sentiment, k) }))
        .collect();
    let peak = daily
        .iter()
        .max_by_key(|b| b["count"].as_u64().unwrap_or(0))
        .map(|b| format!("{} ({})", b["date"].as_str().unwrap_or("?"), b["count"]))
        .unwrap_or_default();
    let scope = format!(
        "{} {days} hari terakhir{}{}",
        what.to_lowercase(),
        query
            .as_ref()
            .map(|q| format!(" dengan kata kunci \"{q}\""))
            .unwrap_or_default(),
        source
            .as_ref()
            .map(|s| format!(" dari {s}"))
            .unwrap_or_default(),
    );
    let mut summary = format!(
        "{scope}: total {total_n}; positif {} ({}), netral {}, negatif {} ({}); hari tersibuk {peak}; {} teratas: {}.\n",
        sentiment["pos"],
        pct(&json!(share(&sentiment, "pos"))),
        sentiment["neu"],
        sentiment["neg"],
        pct(&json!(share(&sentiment, "neg"))),
        src_label.to_lowercase(),
        list_line(&sources, "source", 5),
    );
    if days <= 14 {
        summary.push_str("Per hari (tanggal: total, positif/netral/negatif):\n");
        for d in &daily {
            summary.push_str(&format!(
                "- {}: {}, {}/{}/{}\n",
                d["date"].as_str().unwrap_or("?"),
                d["count"],
                d["pos"],
                d["neu"],
                d["neg"]
            ));
        }
    }
    summary.push_str("Contoh terbaru:\n");
    for s in samples.iter().take(4) {
        summary.push_str(&format!(
            "- [{}] {} ({})\n",
            s["sentiment"].as_str().unwrap_or("?"),
            s["title"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(90)
                .collect::<String>(),
            s["source"].as_str().unwrap_or(""),
        ));
    }
    let blocks = vec![stats(vec![
        (&format!("Total {unit}"), json!(total_n), "int"),
        (
            "Rata-rata per hari",
            json!(total_n as f64 / f64::from(days.max(1))),
            "int",
        ),
        ("Bernada positif", json!(share(&sentiment, "pos")), "pct"),
        ("Bernada negatif", json!(share(&sentiment, "neg")), "pct"),
    ])];
    let mut daily_cols = vec![dim("date", "Tanggal", "date")];
    daily_cols.extend(sentiment_cols(unit));
    let mut src_cols = vec![dim("source", src_label, "text")];
    src_cols.extend(sentiment_cols(unit));
    let datasets = vec![
        Dataset::new(format!("{what} per hari"), daily_cols, daily),
        Dataset::new(
            format!("Sentimen {unit}"),
            vec![
                dim("label", "Sentimen", "text"),
                measure("count", &format!("Jumlah {unit}"), "int"),
                measure("share", "Pangsa", "pct"),
            ],
            sentiment_rows,
        ),
        Dataset::new(format!("{src_label} teratas"), src_cols, sources),
        Dataset::new(
            format!("Contoh {unit} terbaru"),
            vec![
                dim("title", "Judul", "text"),
                dim("source", src_label, "text"),
                dim("date", "Tanggal", "date"),
                dim("sentiment", "Sentimen", "sentiment"),
            ],
            samples,
        ),
    ];
    Ok(ToolOutput {
        blocks,
        datasets,
        summary,
    })
}

async fn top_entities(
    state: &AppState,
    kind: &str,
    days: u32,
    query: Option<String>,
    scope: &str,
) -> Result<ToolOutput, ApiError> {
    let q = DataQuery {
        days: Some(days),
        q: query.clone(),
        ..Default::default()
    };
    q.validate()?;
    let (index, query_body) = scoped_query(&q, scope);
    let limit = 15;
    let mut aggs = Map::new();
    if kind == "person" {
        let (mut person, mut aliases) = person_aggregations(limit);
        person["aggs"] = sentiment_sub();
        aliases["aggs"] = sentiment_sub();
        aggs.insert("person".into(), person);
        aggs.insert("person_aliases".into(), aliases);
    } else {
        let field = match kind {
            "organization" => "ner.organization",
            "location" => "ner.location",
            _ => "asset_tag.emiten",
        };
        aggs.insert(
            kind.into(),
            json!({ "terms": { "field": field, "size": limit }, "aggs": sentiment_sub() }),
        );
    }
    let body = json!({ "size": 0, "track_total_hits": true, "query": query_body, "aggs": aggs });
    let res = state.es.search(&index, &body).await?;
    // Sentimen per nama (termasuk bucket alias tokoh).
    let mut sent: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();
    let agg = if kind == "person" { "person" } else { kind };
    for b in raw_buckets(&res, agg) {
        sent.insert(bucket_key(b), sub_sentiment(b));
    }
    if let Some(m) = res
        .pointer("/aggregations/person_aliases/buckets")
        .and_then(Value::as_object)
    {
        for (name, b) in m {
            sent.insert(name.clone(), sub_sentiment(b));
        }
    }
    let items = if kind == "person" {
        person_buckets(&res, limit)
    } else {
        buckets(&res, kind)
    };
    let rows: Vec<Value> = items
        .iter()
        .filter_map(|b| {
            let key = b["key"].as_str()?.to_string();
            let s = sent.get(&key).copied().unwrap_or_default();
            Some(sentiment_row("name", key, b["count"].as_u64()?, s))
        })
        .collect();
    let label = match kind {
        "person" => "Tokoh",
        "organization" => "Organisasi",
        "location" => "Lokasi",
        _ => "Emiten",
    };
    let summary = format!(
        "{label} paling sering disebut ({scope}, {days} hari{}; {} dokumen): {}.",
        query
            .as_ref()
            .map(|q| format!(", kata kunci \"{q}\""))
            .unwrap_or_default(),
        total(&res),
        list_line(&rows, "name", 10),
    );
    let mut cols = vec![dim(
        "name",
        label,
        if kind == "emiten" { "ticker" } else { "text" },
    )];
    cols.extend(sentiment_cols("dokumen"));
    Ok(ToolOutput {
        blocks: vec![],
        datasets: vec![Dataset::new(
            format!("{label} paling sering disebut"),
            cols,
            rows,
        )],
        summary,
    })
}

async fn stock_detail(state: &AppState, ticker: &str) -> Result<ToolOutput, ApiError> {
    let d = emiten::build_detail(state, ticker).await?;
    let v = &d["valuation"];
    let s = &d["screener"];
    let prices: Vec<(String, f64)> = d["prices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p[0].as_str()?.to_string(), num(&p[1])?)))
        .collect();
    let last_year = thin(&prices[prices.len().saturating_sub(250)..], 120);
    let fair = num(&v["fair"]);
    let price_rows: Vec<Value> = last_year
        .into_iter()
        .map(|(date, close)| json!({ "date": date, "close": close, "fair": fair }))
        .collect();
    let verdict = match v["verdict"].as_str() {
        Some("murah") => "Di bawah harga wajar",
        Some("mahal") => "Di atas harga wajar",
        Some("wajar") => "Sekitar harga wajar",
        _ => "Data belum cukup",
    };
    let annual: Vec<Value> = d["annual"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| num(&a["revenue"]).is_some() || num(&a["net_income"]).is_some())
        .map(|a| json!({
            "year": a["fiscal_year"].as_i64().map(|y| y.to_string()).unwrap_or_else(|| a["fiscal_year"].to_string()),
            "revenue": a["revenue"], "net_income": a["net_income"], "eps": a["eps"],
            "roe": a["roe"], "net_margin": a["net_margin"], "der": a["der"],
        }))
        .collect();
    let quarterly: Vec<Value> = d["quarterly"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let pe = a["period_end"].as_str()?;
            let qn = pe.get(5..7)?.parse::<u32>().ok()?.div_ceil(3);
            Some(json!({
                "quarter": format!("Q{qn} {}", pe.get(0..4)?),
                "revenue": a["revenue"], "net_income": a["net_income"],
                "net_income_yoy": a["net_income_yoy"], "roe_ttm": a["roe_ttm"],
            }))
        })
        .collect();
    let methods: Vec<Value> = v["methods"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| num(&m["value"]).is_some())
        .map(|m| json!({ "method": m["name"], "value": m["value"], "price": d["quote"]["price"] }))
        .collect();
    let mut dividends: Vec<Value> = d["dividends"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .take(10)
        .map(|x| json!({ "ex_date": x["ex_date"], "dps": x["dividend_per_share"], "yield": x["yield"] }))
        .collect();
    dividends.reverse(); // terlama → terbaru untuk grafik
    let ratio = |label: &str, val: String| json!({ "metric": label, "value": val });
    let ratios = vec![
        ratio("PER TTM", mult(&s["per_ttm"])),
        ratio("PBV", mult(&s["pbv"])),
        ratio("ROE", pct(&s["roe"])),
        ratio("Margin bersih", pct(&s["net_margin"])),
        ratio("DER", mult(&s["der"])),
        ratio("Dividend yield", pct(&s["dividend_yield"])),
        ratio("Return 1 tahun", pct(&s["return_1y"])),
        ratio("Market cap", rp_big(&s["market_cap"])),
    ];
    let name = d["company"]["name"].as_str().unwrap_or(ticker);
    let blocks = vec![
        stats(vec![
            ("Harga terakhir", d["quote"]["price"].clone(), "idr"),
            ("Harga wajar", v["fair"].clone(), "idr"),
            ("Margin of safety", v["margin_of_safety"].clone(), "pct"),
            ("Status", json!(verdict), "text"),
        ]),
        json!({ "type": "link", "label": format!("Buka detail {ticker} — {name}"), "ticker": ticker }),
    ];
    let datasets = vec![
        Dataset::new(
            format!("Harga {ticker} 1 tahun"),
            vec![
                dim("date", "Tanggal", "date"),
                measure("close", "Harga penutupan", "idr"),
                measure("fair", "Harga wajar", "idr"),
            ],
            price_rows,
        ),
        Dataset::new(
            format!("Kinerja tahunan {ticker}"),
            vec![
                dim("year", "Tahun", "text"),
                measure("revenue", "Pendapatan", "idr_big"),
                measure("net_income", "Laba bersih", "idr_big"),
                measure("eps", "EPS", "idr"),
                measure("roe", "ROE", "pct"),
                measure("net_margin", "Margin bersih", "pct"),
                measure("der", "DER", "mult"),
            ],
            annual,
        ),
        Dataset::new(
            format!("Kinerja kuartalan {ticker}"),
            vec![
                dim("quarter", "Kuartal", "text"),
                measure("revenue", "Pendapatan", "idr_big"),
                measure("net_income", "Laba bersih", "idr_big"),
                measure("net_income_yoy", "Laba YoY", "pct"),
                measure("roe_ttm", "ROE TTM", "pct"),
            ],
            quarterly,
        ),
        Dataset::new(
            format!("Harga wajar {ticker} per metode"),
            vec![
                dim("method", "Metode", "text"),
                measure("value", "Nilai wajar", "idr"),
                measure("price", "Harga sekarang", "idr"),
            ],
            methods,
        ),
        Dataset::new(
            format!("Riwayat dividen {ticker}"),
            vec![
                dim("ex_date", "Tanggal ex", "date"),
                measure("dps", "Dividen per saham", "idr"),
                measure("yield", "Yield", "pct"),
            ],
            dividends,
        ),
        Dataset::new(
            format!("Rasio kunci {ticker}"),
            vec![
                dim("metric", "Metrik", "text"),
                dim("value", "Nilai", "text"),
            ],
            ratios,
        ),
    ];
    Ok(ToolOutput {
        blocks,
        datasets,
        summary: stock_summary(ticker, &d),
    })
}

/// Ringkasan padat detail saham untuk penulis jawaban (jauh lebih pendek dari prompt analisis
/// emiten penuh: hemat token).
fn stock_summary(ticker: &str, d: &Value) -> String {
    let v = &d["valuation"];
    let s = &d["screener"];
    let mut out = format!(
        "{ticker} ({}, {}). Harga {} ({}); harga wajar {} (rentang {}–{}), margin of safety {}, status {}.\n\
PER {}, PBV {}, ROE {}, margin bersih {}, DER {}, yield {}, return 1 thn {}, market cap {}.\n",
        d["company"]["name"].as_str().unwrap_or("?"),
        d["company"]["sector"].as_str().unwrap_or("?"),
        rp(&d["quote"]["price"]),
        d["quote"]["date"].as_str().unwrap_or("?"),
        rp(&v["fair"]),
        rp(&v["low"]),
        rp(&v["high"]),
        pct(&v["margin_of_safety"]),
        v["verdict"].as_str().unwrap_or("?"),
        mult(&s["per_ttm"]),
        mult(&s["pbv"]),
        pct(&s["roe"]),
        pct(&s["net_margin"]),
        mult(&s["der"]),
        pct(&s["dividend_yield"]),
        pct(&s["return_1y"]),
        rp_big(&s["market_cap"]),
    );
    out.push_str("Tahunan (pendapatan/laba/ROE):");
    for a in d["annual"].as_array().into_iter().flatten() {
        out.push_str(&format!(
            " {} {}/{}/{};",
            a["fiscal_year"],
            rp_big(&a["revenue"]),
            rp_big(&a["net_income"]),
            pct(&a["roe"])
        ));
    }
    if let Some(q) = d["quarterly"].as_array().and_then(|q| q.last()) {
        out.push_str(&format!(
            "\nKuartal terakhir {}: laba {} (YoY {}).",
            q["period_end"].as_str().unwrap_or("?"),
            rp_big(&q["net_income"]),
            pct(&q["net_income_yoy"])
        ));
    }
    let n = &d["news"];
    out.push_str(&format!(
        "\nBerita {} hari: {} (positif {}, negatif {}).",
        n["days"], n["total"], n["sentiment"]["pos"], n["sentiment"]["neg"]
    ));
    out
}

async fn screener_rows(
    state: &AppState,
    query: Value,
    sort: Value,
    size: u32,
) -> Result<Vec<Value>, ApiError> {
    let body = json!({
        "size": size,
        "query": query,
        "sort": sort,
        "collapse": { "field": "ticker", "inner_hits": {
            "name": "latest", "size": 1, "sort": [{ "snapshot_date": "desc" }], "_source": LIST_FIELDS
        } },
        "_source": false
    });
    let res = state.es.search(SCREENER, &body).await?;
    Ok(res
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|h| h.pointer("/inner_hits/latest/hits/hits/0/_source").cloned())
        .collect())
}

fn stock_cols() -> Vec<Col> {
    vec![
        dim("ticker", "Kode", "ticker"),
        dim("name", "Nama", "text"),
        dim("industry", "Industri", "text"),
        measure("price", "Harga", "idr"),
        measure("market_cap", "Market cap", "idr_big"),
        measure("per_ttm", "PER", "mult"),
        measure("pbv", "PBV", "mult"),
        measure("roe", "ROE", "pct"),
        measure("dividend_yield", "Dividend yield", "pct"),
        measure("return_1y", "Return 1 tahun", "pct"),
    ]
}

fn stock_line(r: &Value) -> String {
    format!(
        "- {} ({}): harga {}, market cap {}, PER {}, PBV {}, ROE {}, yield {}, return 1 thn {}",
        r["ticker"].as_str().unwrap_or("?"),
        r["name"].as_str().unwrap_or("?"),
        rp(&r["price"]),
        rp_big(&r["market_cap"]),
        mult(&r["per_ttm"]),
        mult(&r["pbv"]),
        pct(&r["roe"]),
        pct(&r["dividend_yield"]),
        pct(&r["return_1y"]),
    )
}

async fn stock_compare(state: &AppState, tickers: &[String]) -> Result<ToolOutput, ApiError> {
    let rows_q = json!({ "terms": { "ticker": tickers } });
    let price_body = json!({
        "size": 3000,
        "query": { "bool": { "filter": [
            { "terms": { "ticker": tickers } },
            { "range": { "date": { "gte": "now-1y/d" } } }
        ] } },
        "sort": [{ "date": "asc" }],
        "_source": ["ticker", "date", "close"]
    });
    let (rows, daily, live) = tokio::try_join!(
        screener_rows(
            state,
            rows_q,
            json!([{ "market_cap": { "order": "desc", "missing": "_last" } }]),
            10
        ),
        state.es.search(PRICES, &price_body),
        state.es.search(LIVE_INDEX, &price_body),
    )?;
    if rows.is_empty() {
        return Err(ApiError::NotFound);
    }
    // Per tanggal: harga tiap ticker (harga live menimpa harian), lalu indeks awal = 100.
    let mut per: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    for res in [&daily, &live] {
        for h in res
            .pointer("/hits/hits")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let s = &h["_source"];
            if let (Some(t), Some(d), Some(c)) =
                (s["ticker"].as_str(), s["date"].as_str(), num(&s["close"]))
            {
                per.entry(t.to_string())
                    .or_default()
                    .insert(d.get(0..10).unwrap_or(d).to_string(), c);
            }
        }
    }
    let found: Vec<&String> = tickers.iter().filter(|t| per.contains_key(*t)).collect();
    let dates: Vec<String> = per
        .values()
        .flat_map(|m| m.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let bases: BTreeMap<&String, f64> = found
        .iter()
        .filter_map(|t| Some((*t, *per.get(*t)?.values().next()?)))
        .collect();
    let idx_rows: Vec<Value> = thin(&dates, 120)
        .into_iter()
        .map(|d| {
            let mut row = json!({ "date": d });
            for t in &found {
                if let (Some(c), Some(b)) = (per[*t].get(&d), bases.get(*t)) {
                    row[t.as_str()] = json!(c / b * 100.0);
                }
            }
            row
        })
        .collect();
    let mut summary = String::from("Perbandingan saham (data screener terbaru):\n");
    for r in &rows {
        summary.push_str(&stock_line(r));
        summary.push('\n');
    }
    for t in &found {
        if let (Some(last), Some(b)) = (per[*t].values().last(), bases.get(*t)) {
            summary.push_str(&format!(
                "- {t}: perubahan harga 1 tahun {:+.1}%\n",
                last / b * 100.0 - 100.0
            ));
        }
    }
    let missing: Vec<&String> = tickers
        .iter()
        .filter(|t| !rows.iter().any(|r| r["ticker"] == t.as_str()))
        .collect();
    if !missing.is_empty() {
        summary.push_str(&format!("Tidak ditemukan: {missing:?}\n"));
    }
    // Kolom per ticker: kunci harus 'static → bocorkan string pendek (≤5 ticker per pertanyaan).
    let mut idx_cols = vec![dim("date", "Tanggal", "date")];
    for t in &found {
        let key: &'static str = Box::leak(t.to_string().into_boxed_str());
        idx_cols.push(measure(key, t, "int"));
    }
    let datasets = vec![
        Dataset::new("Pergerakan harga 1 tahun (awal = 100)", idx_cols, idx_rows),
        Dataset::new("Perbandingan rasio", stock_cols(), rows),
    ];
    Ok(ToolOutput {
        blocks: vec![],
        datasets,
        summary,
    })
}

async fn stock_screener(state: &AppState, tool: &Tool) -> Result<ToolOutput, ApiError> {
    let Tool::StockScreener {
        sector,
        industry,
        sort,
        limit,
        min_roe,
        max_per,
        max_pbv,
        min_yield,
    } = tool
    else {
        return Err(ApiError::BadRequest("alat tidak cocok".into()));
    };
    let mut filter = vec![];
    if let Some(s) = sector {
        filter.push(json!({ "term": { "sector": s } }));
    }
    if let Some(i) = industry {
        filter.push(json!({ "prefix": { "industry": { "value": i, "case_insensitive": true } } }));
    }
    let mut range = |field: &str, op: &str, v: &Option<f64>| {
        if let Some(x) = v {
            filter.push(json!({ "range": { field: { op: x } } }));
        }
    };
    range("roe", "gte", min_roe);
    range("dividend_yield", "gte", min_yield);
    if max_per.is_some() {
        range("per_ttm", "gt", &Some(0.0));
    }
    range("per_ttm", "lte", max_per);
    range("pbv", "lte", max_pbv);
    let &(_, field, order) = SORTS.iter().find(|s| s.0 == sort).unwrap_or(&SORTS[0]);
    let rows = screener_rows(
        state,
        json!({ "bool": { "filter": filter } }),
        json!([{ field: { "order": order, "missing": "_last" } }, { "market_cap": { "order": "desc", "missing": "_last" } }]),
        *limit,
    )
    .await?;
    let label = stock_cols()
        .into_iter()
        .find(|c| c.key == field)
        .map_or_else(|| field.to_string(), |c| c.label);
    let criteria = [
        sector.as_ref().map(|s| format!("sektor {s}")),
        industry.as_ref().map(|s| format!("industri {s}*")),
        min_roe.map(|x| format!("ROE ≥ {:.0}%", x * 100.0)),
        max_per.map(|x| format!("PER ≤ {x}")),
        max_pbv.map(|x| format!("PBV ≤ {x}")),
        min_yield.map(|x| format!("yield ≥ {:.1}%", x * 100.0)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    let mut summary = format!(
        "Screener saham ({}; urut {label} {}): {} hasil.\n",
        if criteria.is_empty() {
            "tanpa filter".into()
        } else {
            criteria
        },
        if order == "asc" {
            "terendah"
        } else {
            "tertinggi"
        },
        rows.len()
    );
    for r in &rows {
        summary.push_str(&stock_line(r));
        summary.push('\n');
    }
    Ok(ToolOutput {
        blocks: vec![],
        datasets: vec![Dataset::new("Hasil screener", stock_cols(), rows)],
        summary,
    })
}

async fn finance_mentions(
    state: &AppState,
    class: Option<String>,
    days: u32,
) -> Result<ToolOutput, ApiError> {
    let q = DataQuery {
        days: Some(days),
        class,
        ..Default::default()
    };
    q.validate()?;
    let res = state
        .es
        .search(NEWS_INDEX, &finance::finance_body(&q, 12))
        .await?;
    let f = finance::finance_json(&q, &res);
    let rows_of = |k: &str| -> Vec<Value> {
        f[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let s = &r["sentiment"];
                let tri = (
                    s["pos"].as_u64().unwrap_or(0),
                    s["neu"].as_u64().unwrap_or(0),
                    s["neg"].as_u64().unwrap_or(0),
                );
                Some(sentiment_row(
                    "key",
                    r["key"].as_str()?.to_string(),
                    r["count"].as_u64()?,
                    tri,
                ))
            })
            .collect()
    };
    let classes: Vec<Value> = f["classes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some(
                json!({ "class": r["label"].as_str().or(r["key"].as_str())?, "count": r["count"] }),
            )
        })
        .collect();
    let summary = format!(
        "Berita keuangan {days} hari: {} berita menyebut aset (cakupan penanda aset {} dari {} berita). Sentimen positif {}, negatif {}.\nEmiten: {}.\nKomoditas: {}.\nKelas aset: {}.",
        f["documents"],
        f["tagged"],
        f["scanned"],
        pct(&json!(share(&f["sentiment"], "pos"))),
        pct(&json!(share(&f["sentiment"], "neg"))),
        list_line(&rows_of("emiten"), "key", 12),
        list_line(&rows_of("komoditas"), "key", 10),
        classes
            .iter()
            .map(|c| format!("{} {}", c["class"].as_str().unwrap_or("?"), c["count"]))
            .collect::<Vec<_>>()
            .join(", "),
    );
    let with_key = |label: &str, fmt: &'static str| {
        let mut c = vec![dim("key", label, fmt)];
        c.extend(sentiment_cols("berita"));
        c
    };
    let blocks = vec![stats(vec![
        ("Berita keuangan", f["documents"].clone(), "int"),
        (
            "Bernada positif",
            json!(share(&f["sentiment"], "pos")),
            "pct",
        ),
        (
            "Bernada negatif",
            json!(share(&f["sentiment"], "neg")),
            "pct",
        ),
    ])];
    let datasets = vec![
        Dataset::new(
            "Emiten paling diberitakan",
            with_key("Emiten", "ticker"),
            rows_of("emiten"),
        ),
        Dataset::new(
            "Komoditas paling diberitakan",
            with_key("Komoditas", "text"),
            rows_of("komoditas"),
        ),
        Dataset::new(
            "Berita per kelas aset",
            vec![
                dim("class", "Kelas aset", "text"),
                measure("count", "Jumlah berita", "int"),
            ],
            classes,
        ),
    ];
    Ok(ToolOutput {
        blocks,
        datasets,
        summary,
    })
}

/// Dataset contoh untuk uji modul visual.
#[cfg(test)]
pub fn test_dataset() -> Vec<Dataset> {
    let mut a = Dataset::new(
        "Harian",
        vec![
            dim("date", "Tanggal", "date"),
            measure("count", "Jumlah", "int"),
            measure("pos", "Positif", "int"),
            measure("neg", "Negatif", "int"),
        ],
        vec![
            json!({ "date": "2026-12-01", "count": 10, "pos": 3, "neg": 2 }),
            json!({ "date": "2026-12-02", "count": 12, "pos": 4, "neg": 5 }),
        ],
    );
    a.id = "d1".into();
    let mut b = Dataset::new(
        "Saham",
        vec![
            dim("ticker", "Kode", "ticker"),
            measure("per", "PER", "mult"),
            measure("roe", "ROE", "pct"),
        ],
        vec![
            json!({ "ticker": "A", "per": 10.0, "roe": 0.2 }),
            json!({ "ticker": "B", "per": 5.0, "roe": 0.3 }),
            json!({ "ticker": "C", "per": 8.0, "roe": 0.1 }),
            json!({ "ticker": "D", "per": 12.0, "roe": 0.25 }),
        ],
    );
    b.id = "d2".into();
    vec![a, b]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_validates_tools() {
        assert_eq!(
            parse_tool(
                &json!({ "name": "news_trend", "args": { "query": "  banjir   jakarta ", "days": 500, "source": "Kompas" } })
            ),
            Some(Tool::NewsTrend {
                query: Some("banjir jakarta".into()),
                days: 90,
                source: Some("kompas".into())
            })
        );
        assert_eq!(
            parse_tool(&json!({ "name": "stock_detail", "args": { "ticker": "bbri.jk" } })),
            Some(Tool::StockDetail {
                ticker: "BBRI".into()
            })
        );
        assert_eq!(
            parse_tool(&json!({ "name": "stock_detail", "args": { "ticker": "B-R" } })),
            None
        );
        assert_eq!(
            parse_tool(&json!({ "name": "drop_index", "args": {} })),
            None
        );
        assert_eq!(
            parse_tool(&json!({ "name": "stock_compare", "args": { "tickers": ["BBRI"] } })),
            None
        );
        assert_eq!(
            parse_tool(
                &json!({ "name": "top_entities", "args": { "kind": "Person", "scope": "raw" } })
            ),
            Some(Tool::TopEntities {
                kind: "person".into(),
                days: 30,
                query: None,
                scope: "all".into()
            })
        );
        assert_eq!(
            parse_tool(&json!({ "name": "top_entities", "args": { "kind": "_id" } })),
            None
        );
    }

    #[test]
    fn screener_args_are_normalised() {
        let t = parse_tool(&json!({ "name": "stock_screener", "args": {
            "sector": "financial services", "industry": "banks", "sort": "dividend_yield", "limit": 100,
            "min_roe_pct": "15%", "max_per": 10, "min_yield_pct": 5
        } }))
        .unwrap();
        assert_eq!(
            t,
            Tool::StockScreener {
                sector: Some("Financial Services".into()),
                industry: Some("banks".into()),
                sort: "dividend_yield".into(),
                limit: 20,
                min_roe: Some(0.15),
                max_per: Some(10.0),
                max_pbv: None,
                min_yield: Some(0.05),
            }
        );
        let bad = parse_tool(
            &json!({ "name": "stock_screener", "args": { "sector": "Crypto", "sort": "_score" } }),
        )
        .unwrap();
        assert!(
            matches!(bad, Tool::StockScreener { sector: None, ref sort, .. } if sort == "market_cap")
        );
    }

    #[test]
    fn thinning_keeps_last_point() {
        let pts: Vec<u32> = (0..10).collect();
        assert_eq!(thin(&pts, 20), pts);
        assert_eq!(thin(&pts, 4), vec![0, 3, 6, 9]);
        assert_eq!(
            thin(&(0..11).collect::<Vec<u32>>(), 4),
            vec![0, 3, 6, 9, 10]
        );
    }
}
