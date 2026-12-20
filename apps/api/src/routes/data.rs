//! Endpoint baca data dari index bersih: ringkasan, daftar berita, daftar post sosial.
mod chat;
mod chat_tools;
mod chat_visuals;
mod emiten;
mod finance;
mod geo;
mod insight;
pub use chat::chat;
pub use emiten::{emiten_detail, emiten_list};
pub use finance::finance;
pub use geo::geospatial;
pub use insight::emiten_insight;

use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::{
    AppState,
    auth::AuthUser,
    error::ApiError,
    es::{NEWS_INDEX, SOCIAL_INDEX},
};

/// Kunci menu (sub-menu Dashboard) yang membuka tiap endpoint.
const P_OVERVIEW: &str = "dashboard";
const P_NEWS: &str = "dashboard.news";
const P_SOCIAL: &str = "dashboard.social";
const P_ENTITIES: &str = "dashboard.entities";
const P_GEOSPATIAL: &str = "dashboard.geospatial";
const P_FINANCE: &str = "dashboard.finance";
const P_EMITEN: &str = "dashboard.emiten";
const P_CHAT: &str = "dashboard.chat";

fn require(user: &AuthUser, key: &str) -> Result<(), ApiError> {
    if user.can(key) {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

/// Izin menu + rate limit data per user.
fn guard(state: &AppState, user: &AuthUser, key: &str) -> Result<(), ApiError> {
    require(user, key)?;
    state
        .limits
        .data
        .check(&user.id)
        .map_err(ApiError::RateLimited)
}
const MAX_WINDOW: u32 = 10_000;
const PERSON_FIELD: &str = "ner.person";
const PERSON_ALIASES: &[(&str, &[&str])] = &[
    (
        "Prabowo Subianto",
        &["Prabowo", "Presiden Prabowo", "Presiden Prabowo Subianto"],
    ),
    (
        "Andi Amran Sulaiman",
        &["Amran", "Amran Sulaiman", "Mentan Amran"],
    ),
    (
        "Joko Widodo",
        &["Jokowi", "Presiden Jokowi", "Presiden Joko Widodo"],
    ),
];
const GENERIC_PERSON_LABELS: &[&str] = &["Presiden", "presiden", "Korban", "korban"];

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DataQuery {
    /// Rentang hari ke belakang (1–365). Bawaan 30.
    pub days: Option<u32>,
    /// Kata kunci pencarian teks.
    pub q: Option<String>,
    /// `pos` | `neu` | `neg`
    pub sentiment: Option<String>,
    /// Sumber berita (`source`) atau platform sosial (`platform`).
    pub source: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
    /// Entitas: `all` | `news` | `social`
    pub scope: Option<String>,
    /// Entitas: jumlah item per kelompok (5–20).
    pub limit: Option<u32>,
    /// Geospasial: kode provinsi untuk rincian kabupaten/kota.
    pub province: Option<String>,
    /// Keuangan: kelas aset (`saham` | `komoditas` | `forex` | `obligasi` | `crypto`).
    pub class: Option<String>,
}

#[derive(Clone, Copy)]
enum Kind {
    News,
    Social,
}

impl Kind {
    fn index(self) -> &'static str {
        match self {
            Kind::News => NEWS_INDEX,
            Kind::Social => SOCIAL_INDEX,
        }
    }
    fn source_field(self) -> &'static str {
        match self {
            Kind::News => "source",
            Kind::Social => "platform",
        }
    }
}

impl DataQuery {
    fn days(&self) -> u32 {
        self.days.unwrap_or(30).clamp(1, 365)
    }

    fn class(&self) -> Option<&str> {
        self.class.as_deref().filter(|c| !c.is_empty())
    }

    fn validate(&self) -> Result<(), ApiError> {
        if self
            .class()
            .is_some_and(|c| !finance::ASSET_CLASSES.contains(&c))
        {
            return Err(ApiError::BadRequest("kelas aset tidak dikenal".into()));
        }
        if let Some(s) = self.sentiment.as_deref().filter(|s| !s.is_empty())
            && !matches!(s, "pos" | "neu" | "neg")
        {
            return Err(ApiError::BadRequest(
                "sentiment harus pos, neu, atau neg".into(),
            ));
        }
        if let Some(s) = self.scope.as_deref().filter(|s| !s.is_empty())
            && !matches!(s, "all" | "news" | "social")
        {
            return Err(ApiError::BadRequest(
                "scope harus all, news, atau social".into(),
            ));
        }
        if self.q.as_deref().is_some_and(|q| q.len() > 200) {
            return Err(ApiError::BadRequest("kata kunci terlalu panjang".into()));
        }
        Ok(())
    }

    /// Filter bersama: rentang waktu, kualitas lolos, sentimen, sumber, kata kunci.
    fn bool_query(&self, kind: Kind) -> Value {
        let mut filter = vec![
            json!({ "range": { "published_at": { "gte": format!("now-{}d/d", self.days()), "lte": "now" } } }),
            json!({ "term": { "quality.status": "pass" } }),
        ];
        if let Some(s) = self.sentiment.as_deref().filter(|s| !s.is_empty()) {
            filter.push(json!({ "term": { "sentiment.label": s } }));
        }
        if let Some(src) = self
            .source
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            filter.push(json!({ "term": { kind.source_field(): src } }));
        }
        let must = match self.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(q) => match kind {
                Kind::News => vec![json!({ "multi_match": {
                    "query": q, "fields": ["title^2", "content"], "operator": "and"
                } })],
                Kind::Social => {
                    vec![json!({ "match": { "text": { "query": q, "operator": "and" } } })]
                }
            },
            None => vec![],
        };
        json!({ "bool": { "filter": filter, "must": must } })
    }
}

fn buckets(v: &Value, agg: &str) -> Vec<Value> {
    v.pointer(&format!("/aggregations/{agg}/buckets"))
        .and_then(Value::as_array)
        .map(|bs| {
            bs.iter()
                .map(|b| {
                    let key = b
                        .get("key_as_string")
                        .or_else(|| b.get("key"))
                        .cloned()
                        .unwrap_or(Value::Null);
                    json!({ "key": key, "count": b.get("doc_count").cloned().unwrap_or(json!(0)) })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn total(v: &Value) -> u64 {
    v.pointer("/hits/total/value")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn sentiment_counts(v: &Value) -> Value {
    let mut out = json!({ "pos": 0, "neu": 0, "neg": 0 });
    for b in buckets(v, "sentiment") {
        if let (Some(k), Some(c)) = (b["key"].as_str(), b["count"].as_u64())
            && let Some(slot) = out.get_mut(k)
        {
            *slot = json!(c);
        }
    }
    out
}

fn summary_body(q: &DataQuery, kind: Kind, with_sources: bool) -> Value {
    let mut body = json!({
        "size": 0,
        "track_total_hits": true,
        "query": q.bool_query(kind),
        "aggs": {
            "sentiment": { "terms": { "field": "sentiment.label", "size": 3 } },
            "volume": { "date_histogram": {
                "field": "published_at",
                "calendar_interval": "day",
                "time_zone": "+07:00",
                "format": "yyyy-MM-dd",
                "min_doc_count": 0,
                "extended_bounds": { "min": format!("now-{}d/d", q.days()), "max": "now/d" }
            } }
        }
    });
    if with_sources {
        body["aggs"]["sources"] = json!({ "terms": { "field": kind.source_field(), "size": 10 } });
    }
    body
}

fn summary_json(v: &Value) -> Value {
    json!({
        "total": total(v),
        "sentiment": sentiment_counts(v),
        "volume": buckets(v, "volume"),
        "sources": buckets(v, "sources"),
    })
}

/// GET /api/v1/overview — ringkasan berita + sosial (sub-menu Ringkasan).
pub async fn overview(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_OVERVIEW)?;
    q.validate()?;
    let (news_body, social_body) = (
        summary_body(&q, Kind::News, false),
        summary_body(&q, Kind::Social, false),
    );
    let (news, social) = tokio::try_join!(
        state.es.search(NEWS_INDEX, &news_body),
        state.es.search(SOCIAL_INDEX, &social_body),
    )?;
    Ok(Json(
        json!({ "days": q.days(), "news": summary_json(&news), "social": summary_json(&social) }),
    ))
}

async fn summary(state: &AppState, q: &DataQuery, kind: Kind) -> Result<Json<Value>, ApiError> {
    q.validate()?;
    let res = state
        .es
        .search(kind.index(), &summary_body(q, kind, true))
        .await?;
    let mut out = summary_json(&res);
    out["days"] = json!(q.days());
    Ok(Json(out))
}

/// GET /api/v1/news/summary
pub async fn news_summary(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_NEWS)?;
    summary(&state, &q, Kind::News).await
}

/// GET /api/v1/social/summary
pub async fn social_summary(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_SOCIAL)?;
    summary(&state, &q, Kind::Social).await
}

fn person_aggregations(limit: u32) -> (Value, Value) {
    let mut excluded = GENERIC_PERSON_LABELS.to_vec();
    let mut filters = Map::new();

    for &(name, aliases) in PERSON_ALIASES {
        let names: Vec<_> = std::iter::once(name)
            .chain(aliases.iter().copied())
            .collect();
        excluded.extend_from_slice(&names);
        // One filter bucket per person counts a document only once across all of their names.
        filters.insert(
            name.to_owned(),
            json!({ "terms": { (PERSON_FIELD): names } }),
        );
    }

    (
        json!({ "terms": { "field": PERSON_FIELD, "size": limit, "exclude": excluded } }),
        json!({ "filters": { "filters": filters } }),
    )
}

fn person_buckets(res: &Value, limit: u32) -> Vec<Value> {
    let mut people = buckets(res, "person");
    if let Some(aliases) = res
        .pointer("/aggregations/person_aliases/buckets")
        .and_then(Value::as_object)
    {
        people.extend(aliases.iter().filter_map(|(name, bucket)| {
            let count = bucket["doc_count"].as_u64()?;
            (count > 0).then(|| json!({ "key": name, "count": count }))
        }));
    }
    people.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .cmp(&a["count"].as_u64())
            .then_with(|| a["key"].as_str().cmp(&b["key"].as_str()))
    });
    people.truncate(limit as usize);
    people
}

fn scoped_query(q: &DataQuery, scope: &str) -> (String, Value) {
    // Filter sumber tidak berlaku lintas jenis, jadi diabaikan di sini.
    let eq = DataQuery {
        source: None,
        ..q.clone()
    };
    match scope {
        "news" => (NEWS_INDEX.to_string(), eq.bool_query(Kind::News)),
        "social" => (SOCIAL_INDEX.to_string(), eq.bool_query(Kind::Social)),
        _ => (
            format!("{NEWS_INDEX},{SOCIAL_INDEX}"),
            json!({ "bool": { "should": [eq.bool_query(Kind::News), eq.bool_query(Kind::Social)], "minimum_should_match": 1 } }),
        ),
    }
}

/// GET /api/v1/entities — tokoh, organisasi, lokasi, emiten (sub-menu Entitas & emiten).
pub async fn entities(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_ENTITIES)?;
    q.validate()?;
    let limit = q.limit.unwrap_or(10).clamp(5, 20);
    let scope = q
        .scope
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("all");
    let (index, query) = scoped_query(&q, scope);
    let terms = |f: &str| json!({ "terms": { "field": f, "size": limit } });
    let (person, person_aliases) = person_aggregations(limit);
    let body = json!({
        "size": 0,
        "track_total_hits": true,
        "query": query,
        "aggs": {
            "person": person,
            "person_aliases": person_aliases,
            "organization": terms("ner.organization"),
            "location": terms("ner.location"),
            "emiten": terms("asset_tag.emiten")
        }
    });
    let res = state.es.search(&index, &body).await?;
    Ok(Json(json!({
        "days": q.days(),
        "scope": scope,
        "documents": total(&res),
        "person": person_buckets(&res, limit),
        "organization": buckets(&res, "organization"),
        "location": buckets(&res, "location"),
        "emiten": buckets(&res, "emiten"),
    })))
}

fn paging(q: &DataQuery) -> Result<(u32, u32), ApiError> {
    let size = q.size.unwrap_or(20).clamp(1, 50);
    let page = q.page.unwrap_or(1).max(1);
    if (page - 1) * size + size > MAX_WINDOW {
        return Err(ApiError::BadRequest(
            "halaman terlalu jauh; persempit pencarian".into(),
        ));
    }
    Ok((page, size))
}

/// Potong teks pada batas karakter.
fn snippet(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    let cut: String = s.chars().take(max).collect();
    format!("{}…", cut.trim_end())
}

async fn list(state: &AppState, q: &DataQuery, kind: Kind) -> Result<Json<Value>, ApiError> {
    q.validate()?;
    let (page, size) = paging(q)?;
    let fields: &[&str] = match kind {
        Kind::News => &[
            "document_id",
            "title",
            "url",
            "source",
            "category",
            "published_at",
            "sentiment.label",
            "sentiment.score",
            "content",
        ],
        Kind::Social => &[
            "item_id",
            "platform",
            "kind",
            "author_username",
            "url",
            "published_at",
            "sentiment.label",
            "sentiment.score",
            "text",
        ],
    };
    let body = json!({
        "from": (page - 1) * size,
        "size": size,
        "track_total_hits": true,
        "query": q.bool_query(kind),
        "sort": [{ "published_at": "desc" }],
        "_source": fields,
    });
    let res = state.es.search(kind.index(), &body).await?;
    let items: Vec<Value> = res
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .map(|h| {
                    let s = &h["_source"];
                    let sentiment = json!({ "label": s.pointer("/sentiment/label"), "score": s.pointer("/sentiment/score") });
                    match kind {
                        Kind::News => json!({
                            "id": h["_id"],
                            "title": s["title"],
                            "url": s["url"],
                            "source": s["source"],
                            "category": s["category"],
                            "published_at": s["published_at"],
                            "sentiment": sentiment,
                            "snippet": snippet(s["content"].as_str().unwrap_or_default(), 240),
                        }),
                        Kind::Social => json!({
                            "id": h["_id"],
                            "platform": s["platform"],
                            "kind": s["kind"],
                            "author": s["author_username"],
                            "url": s["url"],
                            "published_at": s["published_at"],
                            "sentiment": sentiment,
                            "text": snippet(s["text"].as_str().unwrap_or_default(), 280),
                        }),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(Json(
        json!({ "total": total(&res), "page": page, "size": size, "items": items }),
    ))
}

/// GET /api/v1/news
pub async fn news(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_NEWS)?;
    list(&state, &q, Kind::News).await
}

/// GET /api/v1/social
pub async fn social(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_SOCIAL)?;
    list(&state, &q, Kind::Social).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_clamped() {
        assert_eq!(
            DataQuery {
                days: Some(0),
                ..Default::default()
            }
            .days(),
            1
        );
        assert_eq!(
            DataQuery {
                days: Some(9999),
                ..Default::default()
            }
            .days(),
            365
        );
        assert_eq!(DataQuery::default().days(), 30);
    }

    #[test]
    fn rejects_bad_sentiment() {
        let q = DataQuery {
            sentiment: Some("happy".into()),
            ..Default::default()
        };
        assert!(q.validate().is_err());
    }

    #[test]
    fn query_always_filters_quality_and_range() {
        let v = DataQuery::default().bool_query(Kind::News);
        let s = v.to_string();
        assert!(s.contains("\"quality.status\":\"pass\""));
        assert!(s.contains("now-30d/d"));
    }

    #[test]
    fn social_search_uses_text_field() {
        let q = DataQuery {
            q: Some("banjir".into()),
            ..Default::default()
        };
        assert!(q.bool_query(Kind::Social).to_string().contains("\"text\""));
    }

    #[test]
    fn paging_limits_window() {
        assert!(
            paging(&DataQuery {
                page: Some(600),
                size: Some(50),
                ..Default::default()
            })
            .is_err()
        );
        assert_eq!(paging(&DataQuery::default()).unwrap(), (1, 20));
    }

    #[test]
    fn snippet_cuts_on_char_boundary() {
        assert_eq!(snippet("halo  dunia", 50), "halo dunia");
        assert_eq!(snippet("ééééé", 3), "ééé…");
    }

    #[test]
    fn rejects_bad_scope() {
        let q = DataQuery {
            scope: Some("raw".into()),
            ..Default::default()
        };
        assert!(q.validate().is_err());
    }

    #[test]
    fn summary_sources_optional() {
        let q = DataQuery::default();
        assert!(
            summary_body(&q, Kind::News, false)["aggs"]
                .get("sources")
                .is_none()
        );
        assert!(
            summary_body(&q, Kind::Social, true)["aggs"]["sources"]
                .to_string()
                .contains("platform")
        );
    }

    #[test]
    fn permissions_per_submenu() {
        let u = AuthUser {
            id: "x".into(),
            role: "user".into(),
            menus: vec!["dashboard".into(), "dashboard.news".into()],
        };
        assert!(require(&u, P_OVERVIEW).is_ok() && require(&u, P_NEWS).is_ok());
        assert!(require(&u, P_SOCIAL).is_err() && require(&u, P_ENTITIES).is_err());
        assert!(require(&u, P_FINANCE).is_err() && require(&u, P_GEOSPATIAL).is_err());
        assert!(require(&u, P_EMITEN).is_err());
        assert!(require(&u, P_CHAT).is_err());

        let geo_only = AuthUser {
            menus: vec![P_GEOSPATIAL.into()],
            ..u
        };
        assert!(
            require(&geo_only, P_GEOSPATIAL).is_ok() && require(&geo_only, P_ENTITIES).is_err()
        );
    }

    #[test]
    fn clean_indices_only() {
        assert!(!NEWS_INDEX.contains("raw") && !SOCIAL_INDEX.contains("raw"));
    }

    #[test]
    fn person_aliases_share_a_document_bucket_and_leave_the_raw_ranking() {
        let (raw, aliases) = person_aggregations(12);
        let prabowo_names =
            &aliases["filters"]["filters"]["Prabowo Subianto"]["terms"][PERSON_FIELD];
        assert_eq!(
            prabowo_names,
            &json!([
                "Prabowo Subianto",
                "Prabowo",
                "Presiden Prabowo",
                "Presiden Prabowo Subianto"
            ])
        );
        let excluded = raw["terms"]["exclude"].as_array().unwrap();
        for name in prabowo_names.as_array().unwrap() {
            assert!(excluded.contains(name));
        }
        assert!(excluded.contains(&json!("Presiden")));
        assert!(excluded.contains(&json!("korban")));
        assert!(!excluded.contains(&json!("Donald Trump")));
    }

    #[test]
    fn person_ranking_combines_both_aggregations_before_limiting() {
        let response = json!({ "aggregations": {
            "person": { "buckets": [
                { "key": "Donald Trump", "doc_count": 15 },
                { "key": "Gibran Rakabuming Raka", "doc_count": 7 }
            ] },
            "person_aliases": { "buckets": {
                "Prabowo Subianto": { "doc_count": 18 },
                "Joko Widodo": { "doc_count": 0 }
            } }
        } });
        assert_eq!(
            person_buckets(&response, 2),
            vec![
                json!({ "key": "Prabowo Subianto", "count": 18 }),
                json!({ "key": "Donald Trump", "count": 15 }),
            ]
        );
        assert_eq!(person_buckets(&response, 12).len(), 3);
    }
}
