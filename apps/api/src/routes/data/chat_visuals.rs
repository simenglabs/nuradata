//! Visual dinamis chatbot: model memilih jenis grafik + kolom dari dataset hasil alat;
//! di sini spesifikasinya divalidasi terhadap skema dataset lalu diubah jadi blok tampilan.
//! Spesifikasi yang tidak valid dibuang; bila tak ada yang lolos, dipakai pilihan otomatis.
use serde_json::{Value, json};

use super::chat_tools::{Col, Dataset};

pub const MAX_VISUALS: usize = 4;
const MAX_SERIES: usize = 5;
const MAX_CATEGORIES: usize = 30;
const MAX_DONUT: usize = 8;

pub const KINDS: &[&str] = &[
    "line",
    "area",
    "bar",
    "hbar",
    "stacked_bar",
    "donut",
    "scatter",
    "table",
];

fn str_list(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        _ => vec![],
    }
}

fn col_json(c: &Col) -> Value {
    json!({ "key": c.key, "label": c.label, "format": c.format })
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

fn is_time(c: &Col) -> bool {
    c.format == "date"
}

/// Teks label kategori.
fn label_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.chars().take(80).collect()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn title_of(spec: &Value, fallback: &str) -> String {
    spec["title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(90).collect())
        .unwrap_or_else(|| fallback.to_string())
}

/// Ubah satu spesifikasi model menjadi blok tampilan; `None` bila tidak valid.
pub fn build(spec: &Value, datasets: &[Dataset]) -> Option<Value> {
    let kind = spec["type"].as_str()?;
    if !KINDS.contains(&kind) {
        return None;
    }
    let ds = datasets
        .iter()
        .find(|d| Some(d.id.as_str()) == spec["dataset"].as_str())?;
    if ds.rows.is_empty() {
        return None;
    }
    let title = title_of(spec, &ds.title);
    let limit = spec["limit"]
        .as_u64()
        .map_or(MAX_CATEGORIES, |l| (l as usize).clamp(3, MAX_CATEGORIES));

    if kind == "table" {
        let wanted = str_list(&spec["columns"]);
        let mut cols: Vec<&Col> = wanted.iter().filter_map(|k| ds.col(k)).collect();
        if cols.is_empty() {
            cols = ds.cols.iter().collect();
        }
        let rows: Vec<Value> = ds.rows.iter().take(limit).cloned().collect();
        return Some(json!({
            "type": "table", "title": title,
            "columns": cols.into_iter().map(col_json).collect::<Vec<_>>(),
            "rows": rows,
        }));
    }

    let x = ds.col(spec["x"].as_str()?)?;
    // Ukuran: hanya kolom ukuran, format harus sama dengan ukuran pertama.
    let mut ys: Vec<&Col> = vec![];
    for k in str_list(&spec["y"]) {
        if let Some(c) = ds.col(&k).filter(|c| c.measure && c.key != x.key)
            && ys.first().is_none_or(|f| f.format == c.format)
            && !ys.iter().any(|y| y.key == c.key)
        {
            ys.push(c);
        }
    }
    ys.truncate(MAX_SERIES);
    let first = *ys.first()?;

    match kind {
        "scatter" => {
            if !x.measure {
                return None;
            }
            let label_col = ds.cols.iter().find(|c| !c.measure);
            let pts: Vec<Value> = ds
                .rows
                .iter()
                .filter_map(|r| {
                    let lab = label_col
                        .and_then(|c| label_of(&r[c.key]))
                        .unwrap_or_default();
                    Some(json!([num(&r[x.key])?, num(&r[first.key])?, lab]))
                })
                .take(60)
                .collect();
            (pts.len() >= 2).then(|| {
                json!({
                    "type": "chart", "kind": "scatter", "title": title,
                    "x": col_json(x), "y": col_json(first), "format": first.format,
                    "series": [{ "name": first.label, "points": pts }],
                })
            })
        }
        _ => {
            if x.measure {
                return None;
            }
            let time = is_time(x);
            if matches!(kind, "line" | "area") && !time {
                return None;
            }
            let ys: Vec<&Col> = match kind {
                "area" | "donut" => vec![first],
                _ => ys,
            };
            // Urutan kategori: waktu tetap kronologis; kategori lain urut ukuran pertama.
            let mut rows: Vec<&Value> = ds
                .rows
                .iter()
                .filter(|r| label_of(&r[x.key]).is_some())
                .collect();
            if !time {
                let order = spec["sort"].as_str().unwrap_or("desc");
                if order != "none" {
                    // Batang bertumpuk diurutkan menurut total tumpukan, lainnya menurut ukuran pertama.
                    let rank = |r: &Value| -> f64 {
                        if kind == "stacked_bar" {
                            ys.iter().filter_map(|c| num(&r[c.key])).sum()
                        } else {
                            num(&r[first.key]).unwrap_or(f64::MIN)
                        }
                    };
                    rows.sort_by(|a, b| {
                        let (va, vb) = (rank(a), rank(b));
                        if order == "asc" {
                            va.total_cmp(&vb)
                        } else {
                            vb.total_cmp(&va)
                        }
                    });
                }
                let cap = if kind == "donut" {
                    limit.min(MAX_DONUT)
                } else {
                    limit
                };
                rows.truncate(cap);
            }
            if kind == "donut"
                && rows
                    .iter()
                    .any(|r| num(&r[first.key]).is_some_and(|v| v < 0.0))
            {
                return None;
            }
            let series: Vec<Value> = ys
                .iter()
                .map(|c| {
                    let pts: Vec<Value> = rows
                        .iter()
                        .filter_map(|r| Some(json!([label_of(&r[x.key])?, num(&r[c.key])])))
                        .collect();
                    json!({ "name": c.label, "key": c.key, "points": pts })
                })
                .collect();
            let has_values = series.iter().any(|s| {
                s["points"]
                    .as_array()
                    .is_some_and(|p| p.iter().any(|pt| pt[1].is_number()))
            });
            (has_values && rows.len() >= if time { 2 } else { 1 }).then(|| {
                json!({
                    "type": "chart", "kind": kind, "title": title,
                    "x": col_json(x), "format": first.format, "series": series,
                })
            })
        }
    }
}

/// Validasi daftar spesifikasi dari model (maks `MAX_VISUALS`, tanpa duplikat).
pub fn build_all(specs: &Value, datasets: &[Dataset]) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    let mut seen: Vec<String> = vec![];
    for spec in specs.as_array().into_iter().flatten() {
        let sig = format!(
            "{}|{}|{}|{}",
            spec["type"], spec["dataset"], spec["x"], spec["y"]
        );
        if seen.contains(&sig) {
            continue;
        }
        if let Some(b) = build(spec, datasets) {
            seen.push(sig);
            out.push(b);
        }
        if out.len() == MAX_VISUALS {
            break;
        }
    }
    out
}

/// Pilihan otomatis dari bentuk data (dipakai bila model gagal/tidak memberi visual valid).
pub fn defaults(datasets: &[Dataset]) -> Vec<Value> {
    let mut out = vec![];
    for d in datasets {
        let x = d.cols.iter().find(|c| !c.measure);
        let first = d.cols.iter().find(|c| c.measure);
        let spec = match (x, first) {
            (Some(x), Some(m)) if is_time(x) => {
                let ys: Vec<&str> = d
                    .cols
                    .iter()
                    .filter(|c| c.measure && c.format == m.format)
                    .map(|c| c.key)
                    .take(if m.key == "count" { 1 } else { MAX_SERIES })
                    .collect();
                json!({ "type": "line", "dataset": d.id, "x": x.key, "y": ys })
            }
            (Some(x), Some(m)) if d.rows.len() <= 3 => {
                json!({ "type": "donut", "dataset": d.id, "x": x.key, "y": [m.key] })
            }
            (Some(x), Some(m)) => {
                json!({ "type": "hbar", "dataset": d.id, "x": x.key, "y": [m.key], "limit": 12 })
            }
            _ => json!({ "type": "table", "dataset": d.id }),
        };
        if let Some(b) = build(&spec, datasets) {
            out.push(b);
        }
        if out.len() == MAX_VISUALS {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::data::chat_tools::test_dataset;

    fn sets() -> Vec<Dataset> {
        test_dataset()
    }

    #[test]
    fn valid_specs_become_blocks() {
        let ds = sets();
        let line = build(
            &json!({ "type": "line", "dataset": "d1", "x": "date", "y": ["pos", "neg"] }),
            &ds,
        )
        .unwrap();
        assert_eq!(line["kind"], "line");
        assert_eq!(line["series"].as_array().unwrap().len(), 2);
        assert_eq!(line["series"][0]["points"][0], json!(["2026-12-01", 3.0]));

        let bar = build(&json!({ "type": "hbar", "dataset": "d2", "x": "ticker", "y": "roe", "sort": "asc", "limit": 3 }), &ds).unwrap();
        let pts = bar["series"][0]["points"].as_array().unwrap();
        assert_eq!(pts.len(), 3);
        assert_eq!(pts[0][0], "C"); // ROE terendah dulu

        let sc = build(
            &json!({ "type": "scatter", "dataset": "d2", "x": "per", "y": ["roe"] }),
            &ds,
        )
        .unwrap();
        assert_eq!(sc["series"][0]["points"][0], json!([10.0, 0.2, "A"]));

        // tumpukan diurut menurut total (pos+neg), bukan seri pertama
        let st = build(
            &json!({ "type": "stacked_bar", "dataset": "d1", "x": "date", "y": ["pos", "neg"] }),
            &ds,
        )
        .unwrap();
        assert_eq!(st["series"][0]["points"][0][0], "2026-12-01"); // waktu tetap kronologis
    }

    #[test]
    fn invalid_specs_are_rejected() {
        let ds = sets();
        // kolom tak dikenal, dataset tak dikenal, jenis tak dikenal
        assert!(
            build(
                &json!({ "type": "bar", "dataset": "d2", "x": "ticker", "y": ["_id"] }),
                &ds
            )
            .is_none()
        );
        assert!(
            build(
                &json!({ "type": "bar", "dataset": "d9", "x": "ticker", "y": ["roe"] }),
                &ds
            )
            .is_none()
        );
        assert!(
            build(
                &json!({ "type": "pie3d", "dataset": "d2", "x": "ticker", "y": ["roe"] }),
                &ds
            )
            .is_none()
        );
        // garis butuh sumbu waktu; scatter butuh x ukuran
        assert!(
            build(
                &json!({ "type": "line", "dataset": "d2", "x": "ticker", "y": ["roe"] }),
                &ds
            )
            .is_none()
        );
        assert!(
            build(
                &json!({ "type": "scatter", "dataset": "d2", "x": "ticker", "y": ["roe"] }),
                &ds
            )
            .is_none()
        );
        // format campuran: ukuran berbeda format dibuang
        let mixed = build(
            &json!({ "type": "bar", "dataset": "d2", "x": "ticker", "y": ["roe", "per"] }),
            &ds,
        )
        .unwrap();
        assert_eq!(mixed["series"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn defaults_and_dedup() {
        let ds = sets();
        let d = defaults(&ds);
        assert_eq!(d[0]["kind"], "line");
        assert_eq!(d[1]["kind"], "hbar");
        let spec = json!({ "type": "bar", "dataset": "d2", "x": "ticker", "y": ["roe"] });
        assert_eq!(
            build_all(&json!([spec, spec, { "type": "x" }]), &ds).len(),
            1
        );
    }
}
