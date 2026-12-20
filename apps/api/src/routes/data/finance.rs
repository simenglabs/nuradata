//! Analitik keuangan dari `asset_tag` berita: kelas aset, emiten, komoditas, indeks,
//! forex, suku bunga/obligasi, dan kripto, masing-masing dengan sebaran sentimen.

use super::*;

/// Kelas aset yang dikenal penanda aset (`asset_tag.asset_classes`).
pub(super) const ASSET_CLASSES: &[&str] = &["saham", "komoditas", "forex", "obligasi", "crypto"];

/// Kelompok aset: nama agregasi = nama field di bawah `asset_tag`.
const GROUPS: &[&str] = &[
    "emiten",
    "komoditas",
    "indeks",
    "forex",
    "obligasi",
    "crypto",
];

fn sentiment_sub() -> Value {
    json!({ "sentiment": { "terms": { "field": "sentiment.label", "size": 3 } } })
}

fn rows_with_sentiment(field: &str, size: u32) -> Value {
    json!({ "terms": { "field": field, "size": size }, "aggs": sentiment_sub() })
}

pub(super) fn finance_body(q: &DataQuery, limit: u32) -> Value {
    let mut fin_filter = vec![json!({ "exists": { "field": "asset_tag.asset_classes" } })];
    if let Some(c) = q.class() {
        fin_filter.push(json!({ "term": { "asset_tag.asset_classes": c } }));
    }
    let mut aggs = Map::new();
    aggs.insert(
        "sentiment".into(),
        json!({ "terms": { "field": "sentiment.label", "size": 3 } }),
    );
    aggs.insert(
        "volume".into(),
        json!({ "date_histogram": {
            "field": "published_at",
            "calendar_interval": "day",
            "time_zone": "+07:00",
            "format": "yyyy-MM-dd",
            "min_doc_count": 0,
            "extended_bounds": { "min": format!("now-{}d/d", q.days()), "max": "now/d" }
        } }),
    );
    aggs.insert(
        "classes".into(),
        rows_with_sentiment("asset_tag.asset_classes", 10),
    );
    aggs.insert(
        "sources".into(),
        json!({ "terms": { "field": "source", "size": 10 } }),
    );
    for g in GROUPS {
        aggs.insert(
            (*g).into(),
            rows_with_sentiment(&format!("asset_tag.{g}"), limit),
        );
    }
    json!({
        "size": 0,
        "track_total_hits": true,
        "query": q.bool_query(Kind::News),
        "aggs": {
            // Cakupan penanda aset: berapa berita pada rentang ini yang sudah diproses.
            "tagged": { "filter": { "exists": { "field": "asset_tag.annotated_at" } } },
            "fin": { "filter": { "bool": { "filter": fin_filter } }, "aggs": aggs }
        }
    })
}

fn counts(bucket: &Value) -> Value {
    let mut out = json!({ "pos": 0, "neu": 0, "neg": 0 });
    for b in bucket
        .pointer("/sentiment/buckets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let (Some(k), Some(c)) = (b["key"].as_str(), b["doc_count"].as_u64())
            && let Some(slot) = out.get_mut(k)
        {
            *slot = json!(c);
        }
    }
    out
}

fn rows(fin: &Value, agg: &str) -> Vec<Value> {
    fin.pointer(&format!("/{agg}/buckets"))
        .and_then(Value::as_array)
        .map(|bs| {
            bs.iter()
                .map(|b| {
                    json!({
                        "key": b.get("key_as_string").or_else(|| b.get("key")).cloned().unwrap_or(Value::Null),
                        "count": b["doc_count"].as_u64().unwrap_or(0),
                        "sentiment": counts(b),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn plain(fin: &Value, agg: &str) -> Vec<Value> {
    rows(fin, agg)
        .into_iter()
        .map(|r| json!({ "key": r["key"], "count": r["count"] }))
        .collect()
}

pub(super) fn finance_json(q: &DataQuery, res: &Value) -> Value {
    let fin = res
        .pointer("/aggregations/fin")
        .cloned()
        .unwrap_or(Value::Null);
    let mut out = json!({
        "days": q.days(),
        "class": q.class(),
        "scanned": total(res),
        "tagged": res.pointer("/aggregations/tagged/doc_count").and_then(Value::as_u64).unwrap_or(0),
        "documents": fin["doc_count"].as_u64().unwrap_or(0),
        "sentiment": counts(&fin),
        "volume": plain(&fin, "volume"),
        "sources": plain(&fin, "sources"),
        "classes": rows(&fin, "classes"),
    });
    for g in GROUPS {
        out[*g] = json!(rows(&fin, g));
    }
    out
}

/// GET /api/v1/finance — analitik aset keuangan dari berita (sub-menu Keuangan).
pub async fn finance(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_FINANCE)?;
    q.validate()?;
    let limit = q.limit.unwrap_or(10).clamp(5, 20);
    let res = state
        .es
        .search(NEWS_INDEX, &finance_body(&q, limit))
        .await?;
    Ok(Json(finance_json(&q, &res)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_filters_quality_and_tagged_assets() {
        let s = finance_body(&DataQuery::default(), 10).to_string();
        assert!(s.contains("\"quality.status\":\"pass\""));
        assert!(s.contains("asset_tag.asset_classes"));
        assert!(s.contains("asset_tag.emiten") && s.contains("asset_tag.crypto"));
    }

    #[test]
    fn class_filter_is_applied() {
        let q = DataQuery {
            class: Some("saham".into()),
            ..Default::default()
        };
        let b = finance_body(&q, 10);
        let f = b["aggs"]["fin"]["filter"]["bool"]["filter"].to_string();
        assert!(f.contains("\"asset_tag.asset_classes\":\"saham\""));
    }

    #[test]
    fn rejects_unknown_class() {
        let q = DataQuery {
            class: Some("properti".into()),
            ..Default::default()
        };
        assert!(q.validate().is_err());
    }

    #[test]
    fn parses_rows_with_sentiment() {
        let res = json!({
            "hits": { "total": { "value": 100 } },
            "aggregations": {
                "tagged": { "doc_count": 40 },
                "fin": {
                    "doc_count": 7,
                    "sentiment": { "buckets": [{ "key": "neg", "doc_count": 4 }, { "key": "pos", "doc_count": 3 }] },
                    "emiten": { "buckets": [{
                        "key": "BBRI", "doc_count": 5,
                        "sentiment": { "buckets": [{ "key": "pos", "doc_count": 3 }, { "key": "neg", "doc_count": 2 }] }
                    }] }
                }
            }
        });
        let out = finance_json(&DataQuery::default(), &res);
        assert_eq!(out["scanned"], 100);
        assert_eq!(out["tagged"], 40);
        assert_eq!(out["documents"], 7);
        assert_eq!(out["sentiment"], json!({ "pos": 3, "neu": 0, "neg": 4 }));
        assert_eq!(
            out["emiten"],
            json!([{ "key": "BBRI", "count": 5, "sentiment": { "pos": 3, "neu": 0, "neg": 2 } }])
        );
        assert_eq!(out["crypto"], json!([]));
    }
}
