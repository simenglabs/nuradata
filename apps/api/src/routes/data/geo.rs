use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

use serde::Serialize;

use super::*;

const PROVINCES: &str = "nuradata-wilayah-id-provinsi-v1";
const DISTRICTS: &str = "nuradata-wilayah-id-kabkota-v1";
const LOCATION: &str = "ner.location";

#[derive(Deserialize, Serialize)]
struct Region {
    kode: String,
    nama: String,
    parent_kode: Option<String>,
    jenis: Option<String>,
}

impl Region {
    fn province_code(&self) -> &str {
        self.parent_kode.as_deref().unwrap_or(&self.kode)
    }

    fn names(&self) -> Vec<String> {
        let name = self
            .nama
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let mut names = vec![name.clone()];
        if self.parent_kode.is_none() {
            names.push(format!("provinsi {name}"));
            names.extend(
                match self.kode.as_str() {
                    "31" => &["jakarta", "dki jakarta", "dki", "daerah khusus jakarta"][..],
                    "34" => &[
                        "di yogyakarta",
                        "d.i. yogyakarta",
                        "yogyakarta",
                        "diy",
                        "jogja",
                    ][..],
                    _ => &[],
                }
                .iter()
                .map(|&n| n.to_string()),
            );
        } else {
            let bare = [
                "kota administrasi ",
                "kabupaten administrasi ",
                "kabupaten ",
                "kota ",
            ]
            .iter()
            .find_map(|prefix| name.strip_prefix(prefix))
            .unwrap_or(&name);
            names.push(bare.to_owned());
            if self.jenis.as_deref() == Some("kota") {
                names.push(format!("kota {bare}"));
                if self.province_code() == "31" {
                    names.push(format!("kota administrasi {bare}"));
                }
            } else {
                names.extend([
                    format!("kabupaten {bare}"),
                    format!("kab. {bare}"),
                    format!("kab {bare}"),
                ]);
            }
        }
        names
    }
}

type Aliases<'a> = BTreeMap<&'a str, BTreeSet<String>>;

fn alias_maps(regions: &[Region]) -> (Aliases<'_>, Aliases<'_>) {
    let mut candidates: BTreeMap<String, BTreeMap<&str, &Region>> = BTreeMap::new();
    for region in regions {
        for name in region.names() {
            candidates
                .entry(name)
                .or_default()
                .insert(&region.kode, region);
        }
    }

    let mut provinces = Aliases::new();
    let mut districts = Aliases::new();
    for (name, matches) in candidates {
        let variants = [
            name.clone(),
            name.to_uppercase(),
            name.split_whitespace()
                .map(|word| {
                    if matches!(word, "dki" | "di" | "d.i." | "diy" | "ntb" | "ntt") {
                        return word.to_uppercase();
                    }
                    let mut chars = word.chars();
                    chars
                        .next()
                        .into_iter()
                        .flat_map(char::to_uppercase)
                        .chain(chars)
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join(" "),
        ];
        let Some(region) = matches.values().next() else {
            continue;
        };
        let province = region.province_code();

        // Ambiguous labels can still contribute at the province level when all candidates share a province.
        if matches
            .values()
            .all(|other| other.province_code() == province)
        {
            provinces
                .entry(province)
                .or_default()
                .extend(variants.clone());
        }
        if matches.len() == 1 && region.parent_kode.is_some() {
            districts.entry(&region.kode).or_default().extend(variants);
        }
    }

    (provinces, districts)
}

fn terms(names: &BTreeSet<String>) -> Value {
    if names.is_empty() {
        return json!({ "match_none": {} });
    }
    json!({ "terms": { (LOCATION): names } })
}

fn geo_body(
    query: Value,
    filters: &DataQuery,
    visible: &Aliases<'_>,
    parent: Option<&BTreeSet<String>>,
) -> Value {
    let region_filters = visible
        .iter()
        .map(|(&code, names)| (code.to_owned(), terms(names)))
        .collect::<Map<_, _>>();
    let mapped_names = visible.values().flatten().cloned().collect();
    let summary = summary_body(filters, Kind::News, false);
    json!({
        "size": 0,
        "track_total_hits": true,
        "query": query,
        "aggs": {
            "has_location": { "filter": { "exists": { "field": LOCATION } } },
            "parent": { "filter": parent.map(terms).unwrap_or_else(|| json!({ "match_all": {} })) },
            "mapped": { "filter": terms(&mapped_names), "aggs": summary["aggs"] },
            "regions": { "filters": { "filters": region_filters } }
        }
    })
}

fn checked_hits(result: &Value) -> Result<&Vec<Value>, ApiError> {
    if result["timed_out"] == true || result["_shards"]["failed"].as_u64().unwrap_or(0) > 0 {
        return Err(ApiError::Upstream(
            "respons geospasial Elasticsearch tidak lengkap".into(),
        ));
    }
    result
        .pointer("/hits/hits")
        .and_then(Value::as_array)
        .ok_or_else(|| ApiError::Upstream("respons geospasial Elasticsearch tidak valid".into()))
}

#[derive(Serialize)]
struct Shape {
    code: String,
    path: String,
}

#[derive(Serialize)]
struct DisplayMap {
    view_box: String,
    shapes: Vec<Shape>,
}

fn display_map(hits: &[Value], scale: f64) -> DisplayMap {
    let mut bounds = None::<[i32; 4]>;
    let mut shapes = Vec::new();

    for hit in hits {
        let src = &hit["_source"];
        let Some(code) = src["kode"].as_str() else {
            continue;
        };
        let geo = &src["geometry"];
        let polygons = match geo["type"].as_str() {
            Some("Polygon") => vec![&geo["coordinates"]],
            Some("MultiPolygon") => geo["coordinates"]
                .as_array()
                .map(|v| v.iter().collect())
                .unwrap_or_default(),
            _ => continue,
        };

        let mut path = String::new();
        for ring in polygons
            .into_iter()
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(Value::as_array)
        {
            let mut points = ring
                .iter()
                .filter_map(|point| {
                    Some((
                        (point[0].as_f64()? * scale).round() as i32,
                        (-point[1].as_f64()? * scale).round() as i32,
                    ))
                })
                .collect::<Vec<_>>();
            points.dedup();
            if points.first() == points.last() {
                points.pop();
            }
            if points.len() < 3 {
                continue;
            }
            for (i, (x, y)) in points.into_iter().enumerate() {
                let b = bounds.get_or_insert([x, y, x, y]);
                *b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                let command = if i == 0 { 'M' } else { 'L' };
                let _ = write!(path, "{command}{x} {y}");
            }
            path.push('Z');
        }
        if !path.is_empty() {
            shapes.push(Shape {
                code: code.to_owned(),
                path,
            });
        }
    }

    let [left, top, right, bottom] = bounds.unwrap_or([0, 0, 100, 50]);
    let pad = ((right - left).max(bottom - top) / 50).max(2);
    DisplayMap {
        view_box: format!(
            "{} {} {} {}",
            left - pad,
            top - pad,
            right - left + 2 * pad,
            bottom - top + 2 * pad
        ),
        shapes,
    }
}

pub async fn geospatial(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<DataQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_GEOSPATIAL)?;
    q.validate()?;
    let province = q.province.as_deref().filter(|code| !code.is_empty());
    if province.is_some_and(|code| code.len() != 2 || !code.bytes().all(|b| b.is_ascii_digit())) {
        return Err(ApiError::BadRequest("kode provinsi tidak valid".into()));
    }
    let scope = q
        .scope
        .as_deref()
        .filter(|v| !v.is_empty())
        .unwrap_or("all");
    let (index, query) = scoped_query(&q, scope);
    let catalog_query = json!({ "size": 600, "_source": ["kode", "nama", "parent_kode", "jenis"] });
    let catalog_index = format!("{PROVINCES},{DISTRICTS}");
    let map_index = if province.is_some() {
        DISTRICTS
    } else {
        PROVINCES
    };
    let map_query = json!({
        "size": 100, "_source": ["kode", "geometry"],
        "query": province.map(|code| json!({ "term": { "parent_kode": code } }))
            .unwrap_or_else(|| json!({ "match_all": {} }))
    });
    let (catalog, map) = tokio::try_join!(
        state.es.search(&catalog_index, &catalog_query),
        state.es.search(map_index, &map_query)
    )?;
    let regions: Vec<Region> = checked_hits(&catalog)?
        .iter()
        .map(|row| serde_json::from_value(row["_source"].clone()))
        .collect::<Result<_, _>>()
        .map_err(|e| ApiError::Upstream(format!("referensi wilayah: {e}")))?;
    if !regions.iter().any(|r| r.parent_kode.is_none())
        || !regions.iter().any(|r| r.parent_kode.is_some())
    {
        return Err(ApiError::Upstream(
            "referensi provinsi atau kabupaten/kota belum tersedia".into(),
        ));
    }
    let parent = province
        .map(|code| {
            regions
                .iter()
                .find(|r| r.kode == code && r.parent_kode.is_none())
                .ok_or_else(|| ApiError::BadRequest("provinsi tidak ditemukan".into()))
        })
        .transpose()?;
    let map_hits = checked_hits(&map)?;
    if map_hits.is_empty() {
        return Err(ApiError::Upstream("geometri wilayah tidak tersedia".into()));
    }
    let region_visible = |region: &&Region| region.parent_kode.as_deref() == province;
    let (provinces, districts) = alias_maps(&regions);
    let visible = regions
        .iter()
        .filter(region_visible)
        .map(|region| {
            let aliases = if province.is_some() {
                &districts
            } else {
                &provinces
            };
            (
                region.kode.as_str(),
                aliases
                    .get(region.kode.as_str())
                    .cloned()
                    .unwrap_or_default(),
            )
        })
        .collect();
    let body = geo_body(query, &q, &visible, province.and_then(|p| provinces.get(p)));
    let res = state.es.search(&index, &body).await?;
    checked_hits(&res)?;

    let aggs = &res["aggregations"];
    let mapped = &aggs["mapped"];
    let counts = &aggs["regions"]["buckets"];
    let results: Vec<_> = regions
        .iter()
        .filter(region_visible)
        .map(|r| {
            json!({
                "code": r.kode,
                "name": r.nama,
                "kind": r.jenis,
                "count": counts[r.kode.as_str()]["doc_count"].as_u64().unwrap_or_default()
            })
        })
        .collect();
    let metrics = json!({ "aggregations": mapped });
    Ok(Json(json!({
        "documents": total(&res),
        "with_location": aggs["has_location"]["doc_count"],
        "parent_count": aggs["parent"]["doc_count"],
        "covered": mapped["doc_count"],
        "sentiment": sentiment_counts(&metrics),
        "volume": buckets(&metrics, "volume"),
        "regions": results,
        "parent": parent,
        "map": display_map(map_hits, if province.is_some() { 360.0 } else { 25.0 })
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(code: &str, name: &str, parent: Option<&str>, kind: Option<&str>) -> Region {
        Region {
            kode: code.into(),
            nama: name.into(),
            parent_kode: parent.map(str::to_owned),
            jenis: kind.map(str::to_owned),
        }
    }

    #[test]
    fn ambiguous_alias_rolls_up_only_to_a_shared_province() {
        let catalog = [
            region("32", "Jawa Barat", None, None),
            region("32.04", "Bandung", Some("32"), Some("kabupaten")),
            region("32.73", "Kota Bandung", Some("32"), Some("kota")),
            region("32.99", "Nama Sama", Some("32"), Some("kota")),
            region("33.99", "Nama Sama", Some("33"), Some("kabupaten")),
        ];
        let (provinces, districts) = alias_maps(&catalog);
        assert!(provinces["32"].contains("BANDUNG"));
        assert!(!provinces["32"].contains("Nama Sama"));
        assert!(!districts["32.73"].contains("Bandung"));
        assert!(districts["32.73"].contains("Kota Bandung"));
        assert!(districts["32.04"].contains("Kabupaten Bandung"));
    }

    #[test]
    fn coverage_uses_a_union_of_terms_and_preserves_document_filters() {
        let visible = BTreeMap::from([
            (
                "32",
                BTreeSet::from(["Bandung".into(), "Jawa Barat".into()]),
            ),
            ("31", BTreeSet::from(["Jakarta".into()])),
        ]);
        let query = json!({"match": {"title": "banjir"}});
        let body = geo_body(query.clone(), &DataQuery::default(), &visible, None);
        assert_eq!(body["query"], query);
        assert_eq!(
            body["aggs"]["mapped"]["filter"]["terms"][LOCATION],
            json!(["Bandung", "Jakarta", "Jawa Barat"])
        );
        assert_eq!(
            body["aggs"]["regions"]["filters"]["filters"]["32"]["terms"][LOCATION],
            json!(["Bandung", "Jawa Barat"])
        );
    }

    #[test]
    fn map_projects_multipolygons_and_inverts_latitude() {
        let result = display_map(
            &[json!({"_source":{
                "kode":"31", "geometry":{"type":"MultiPolygon","coordinates":[[[[106,-7],[108,-7],[108,-5],[106,-7]]]]}
            }})],
            2.0,
        );
        assert_eq!(result.view_box, "210 8 8 8");
        assert_eq!(result.shapes[0].path, "M212 14L216 14L216 10Z");
    }
}
