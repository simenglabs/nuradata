//! Harga wajar saham dari beberapa metode, lalu nilai tengah gabungan.
//! Semua angka per saham dalam IDR (pipeline sudah mengonversi emiten pelapor USD).
use serde::Serialize;

/// Biaya ekuitas (required return) pasar Indonesia: ±6,5% SBN 10 thn + ±4,5% premi risiko.
pub const COST_OF_EQUITY: f64 = 0.11;
/// Batas atas pertumbuhan jangka panjang (≈ pertumbuhan PDB nominal jangka panjang).
pub const MAX_GROWTH: f64 = 0.05;
/// Ambang verdict: di bawah 85% harga wajar = murah, di atas 115% = mahal.
const CHEAP: f64 = 0.85;
const RICH: f64 = 1.15;
/// Jeda rilis laporan tahunan: EPS tahun buku dipakai mulai 3 bulan setelah tutup buku.
const REPORT_LAG_MONTHS: i64 = 3;
const MIN_BAND_POINTS: usize = 12;
const BAND_MONTHS: usize = 60;

#[derive(Debug, Clone)]
pub struct YearPoint {
    /// `YYYY-MM-DD` akhir tahun buku.
    pub period_end: String,
    pub eps: Option<f64>,
    pub bvps: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub price: f64,
    pub eps_ttm: Option<f64>,
    pub bvps: Option<f64>,
    pub roe: Option<f64>,
    pub dps_12m: Option<f64>,
    pub payout: Option<f64>,
    pub is_bank: bool,
    pub annual: Vec<YearPoint>,
    /// Harga penutupan akhir bulan, urut naik: (`YYYY-MM`, close).
    pub monthly: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Method {
    pub key: &'static str,
    pub name: &'static str,
    pub value: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// Rumus/asumsi, atau alasan metode tidak dipakai.
    pub note: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Valuation {
    pub price: f64,
    pub fair: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// (wajar − harga) / wajar.
    pub margin_of_safety: Option<f64>,
    /// `murah` | `wajar` | `mahal` | `kurang_data`
    pub verdict: &'static str,
    pub methods_used: usize,
    pub methods: Vec<Method>,
    pub assumptions: Assumptions,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Assumptions {
    pub cost_of_equity: f64,
    pub growth: Option<f64>,
}

fn pos(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x > 0.0)
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let idx = q * (sorted.len() - 1) as f64;
    let (lo, hi) = (idx.floor() as usize, idx.ceil() as usize);
    sorted[lo] + (sorted[hi] - sorted[lo]) * (idx - lo as f64)
}

fn month_index(s: &str) -> Option<i64> {
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    Some(y * 12 + m - 1)
}

/// Kelipatan historis per bulan: harga akhir bulan ÷ nilai per saham tahun buku terakhir
/// yang sudah dirilis saat itu. Hanya nilai positif dan wajar (≤ `cap`).
fn monthly_multiples(
    inp: &Inputs,
    per_share: impl Fn(&YearPoint) -> Option<f64>,
    cap: f64,
) -> Vec<f64> {
    let mut years: Vec<(i64, f64)> = inp
        .annual
        .iter()
        .filter_map(|y| {
            Some((
                month_index(&y.period_end)? + REPORT_LAG_MONTHS,
                pos(per_share(y))?,
            ))
        })
        .collect();
    years.sort_by_key(|y| y.0);
    let start = inp.monthly.len().saturating_sub(BAND_MONTHS);
    let mut out: Vec<f64> = inp.monthly[start..]
        .iter()
        .filter_map(|(m, close)| {
            let mi = month_index(&format!("{m}-01"))?;
            let (_, v) = years.iter().rev().find(|(avail, _)| *avail <= mi)?;
            let x = close / v;
            (x.is_finite() && x > 0.0 && x <= cap).then_some(x)
        })
        .collect();
    out.sort_by(|a, b| a.total_cmp(b));
    out
}

fn band(
    key: &'static str,
    name: &'static str,
    label: &str,
    multiples: Vec<f64>,
    current: Option<f64>,
    current_label: &str,
) -> Method {
    let empty = |note: String| Method {
        key,
        name,
        value: None,
        low: None,
        high: None,
        note,
    };
    let Some(cur) = pos(current) else {
        return empty(format!("{current_label} tidak positif"));
    };
    if multiples.len() < MIN_BAND_POINTS {
        return empty(format!(
            "Hanya {} bulan dengan {label} historis positif (perlu {MIN_BAND_POINTS}); laba/nilai buku tahunan lampau negatif atau riwayat pendek",
            multiples.len()
        ));
    }
    let (p25, med, p75) = (
        quantile(&multiples, 0.25),
        quantile(&multiples, 0.5),
        quantile(&multiples, 0.75),
    );
    Method {
        key,
        name,
        value: Some(med * cur),
        low: Some(p25 * cur),
        high: Some(p75 * cur),
        note: format!(
            "Median {label} {} bulan = {med:.2}× (kuartil {p25:.2}–{p75:.2}×) × {current_label}",
            multiples.len()
        ),
    }
}

/// Pertumbuhan berkelanjutan g = ROE × (1 − payout), dibatasi 0…`MAX_GROWTH`.
fn sustainable_growth(inp: &Inputs) -> Option<f64> {
    let roe = inp.roe.filter(|r| r.is_finite())?;
    let retention = 1.0 - inp.payout.filter(|p| p.is_finite()).unwrap_or(0.0);
    Some((roe * retention).clamp(0.0, MAX_GROWTH))
}

pub fn evaluate(inp: &Inputs) -> Valuation {
    let r = COST_OF_EQUITY;
    let g = sustainable_growth(inp);
    let eps = pos(inp.eps_ttm);
    let bvps = pos(inp.bvps);
    let mut methods = Vec::new();

    methods.push(band(
        "per_band",
        "Band PER historis",
        "PER",
        monthly_multiples(inp, |y| y.eps, 200.0),
        inp.eps_ttm,
        "EPS TTM",
    ));
    methods.push(band(
        "pbv_band",
        "Band PBV historis",
        "PBV",
        monthly_multiples(inp, |y| y.bvps, 50.0),
        inp.bvps,
        "BVPS",
    ));

    methods.push(match (eps, bvps) {
        (Some(e), Some(b)) => Method {
            key: "graham",
            name: "Graham Number",
            value: Some((22.5 * e * b).sqrt()),
            low: None,
            high: None,
            note: "√(22,5 × EPS TTM × BVPS); PER 15× dan PBV 1,5× sebagai batas wajar".into(),
        },
        _ => Method {
            key: "graham",
            name: "Graham Number",
            value: None,
            low: None,
            high: None,
            note: "Butuh EPS dan BVPS positif".into(),
        },
    });

    methods.push(match (pos(inp.dps_12m), g) {
        (Some(d), Some(g)) => Method {
            key: "ddm",
            name: "Dividend Discount Model",
            value: Some(d * (1.0 + g) / (r - g)),
            low: None,
            high: None,
            note: format!(
                "DPS 12 bln × (1 + g) ÷ (r − g); r = {:.0}%, g = {:.1}%",
                r * 100.0,
                g * 100.0
            ),
        },
        _ => Method {
            key: "ddm",
            name: "Dividend Discount Model",
            value: None,
            low: None,
            high: None,
            note: "Tidak ada dividen 12 bulan terakhir atau ROE tidak tersedia".into(),
        },
    });

    if inp.is_bank {
        let roe = inp.roe.filter(|x| x.is_finite());
        methods.push(match (roe, g, bvps) {
            (Some(roe), Some(g), Some(b)) if roe > g => {
                let pbv = (roe - g) / (r - g);
                Method {
                    key: "pbv_roe",
                    name: "PBV wajar dari ROE (bank)",
                    value: Some(pbv * b),
                    low: None,
                    high: None,
                    note: format!(
                        "BVPS × (ROE − g) ÷ (r − g) = {pbv:.2}×; ROE {:.1}%",
                        roe * 100.0
                    ),
                }
            }
            _ => Method {
                key: "pbv_roe",
                name: "PBV wajar dari ROE (bank)",
                value: None,
                low: None,
                high: None,
                note: "Butuh ROE di atas pertumbuhan dan BVPS positif".into(),
            },
        });
    }

    let mut values: Vec<f64> = methods.iter().filter_map(|m| pos(m.value)).collect();
    values.sort_by(|a, b| a.total_cmp(b));
    let fair = (!values.is_empty()).then(|| quantile(&values, 0.5));
    let price = inp.price;
    let margin_of_safety = fair.map(|f| (f - price) / f);
    let verdict = match fair {
        Some(f) if values.len() >= 2 && price > 0.0 => {
            if price <= f * CHEAP {
                "murah"
            } else if price >= f * RICH {
                "mahal"
            } else {
                "wajar"
            }
        }
        _ => "kurang_data",
    };
    Valuation {
        price,
        fair,
        low: values.first().copied(),
        high: values.last().copied(),
        margin_of_safety,
        verdict,
        methods_used: values.len(),
        methods,
        assumptions: Assumptions {
            cost_of_equity: r,
            growth: g,
        },
    }
}

/// Harga penutupan terakhir tiap bulan dari seri harian urut naik (`YYYY-MM-DD`, close).
pub fn month_ends(daily: &[(String, f64)]) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for (d, c) in daily {
        let m = d.get(0..7).unwrap_or_default().to_string();
        match out.last_mut() {
            Some(last) if last.0 == m => last.1 = *c,
            _ => out.push((m, *c)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn months(n: usize, close: f64) -> Vec<(String, f64)> {
        (0..n)
            .map(|i| {
                let mi = 2022 * 12 + 3 + i as i64; // mulai April 2022
                (format!("{:04}-{:02}", mi / 12, mi % 12 + 1), close)
            })
            .collect()
    }

    fn base() -> Inputs {
        Inputs {
            price: 1000.0,
            eps_ttm: Some(100.0),
            bvps: Some(500.0),
            roe: Some(0.2),
            dps_12m: Some(50.0),
            payout: Some(0.5),
            is_bank: false,
            annual: vec![YearPoint {
                period_end: "2021-12-31".into(),
                eps: Some(100.0),
                bvps: Some(500.0),
            }],
            monthly: months(24, 1000.0),
        }
    }

    #[test]
    fn bands_use_released_annual_values() {
        let v = evaluate(&base());
        let per = &v.methods[0];
        // PER konstan 10× → wajar = 10 × EPS TTM.
        assert_eq!(per.value, Some(1000.0));
        let pbv = &v.methods[1];
        assert_eq!(pbv.value, Some(1000.0));
    }

    #[test]
    fn graham_and_ddm() {
        let v = evaluate(&base());
        let graham = v.methods.iter().find(|m| m.key == "graham").unwrap();
        assert!((graham.value.unwrap() - (22.5f64 * 100.0 * 500.0).sqrt()).abs() < 1e-9);
        let ddm = v.methods.iter().find(|m| m.key == "ddm").unwrap();
        // g = 0,2 × 0,5 = 0,1 → dibatasi 5%.
        assert!((ddm.value.unwrap() - 50.0 * 1.05 / (0.11 - 0.05)).abs() < 1e-9);
        assert_eq!(v.assumptions.growth, Some(0.05));
    }

    #[test]
    fn short_history_skips_band() {
        let mut i = base();
        i.monthly = months(6, 1000.0);
        let v = evaluate(&i);
        assert_eq!(v.methods[0].value, None);
        assert!(v.methods[0].note.contains("Hanya 6 bulan"));
    }

    #[test]
    fn loss_making_company_skips_earnings_methods() {
        let mut i = base();
        i.eps_ttm = Some(-20.0);
        let v = evaluate(&i);
        assert_eq!(v.methods[0].value, None);
        assert_eq!(
            v.methods.iter().find(|m| m.key == "graham").unwrap().value,
            None
        );
    }

    #[test]
    fn bank_adds_justified_pbv() {
        let mut i = base();
        i.is_bank = true;
        let v = evaluate(&i);
        let m = v.methods.iter().find(|m| m.key == "pbv_roe").unwrap();
        assert!((m.value.unwrap() - 500.0 * (0.2 - 0.05) / (0.11 - 0.05)).abs() < 1e-9);
        assert!(!evaluate(&base()).methods.iter().any(|m| m.key == "pbv_roe"));
    }

    #[test]
    fn verdicts() {
        let mut i = base();
        i.price = 500.0;
        assert_eq!(evaluate(&i).verdict, "murah");
        i.price = 5000.0;
        assert_eq!(evaluate(&i).verdict, "mahal");
        let mut empty = Inputs {
            price: 100.0,
            ..Default::default()
        };
        assert_eq!(evaluate(&empty).verdict, "kurang_data");
        empty.dps_12m = Some(5.0);
        empty.roe = Some(0.1);
        // Hanya satu metode → tetap kurang data untuk verdict.
        assert_eq!(evaluate(&empty).verdict, "kurang_data");
        assert!(evaluate(&empty).fair.is_some());
    }

    #[test]
    fn month_end_closes() {
        let d = vec![
            ("2026-11-27".to_string(), 1.0),
            ("2026-11-30".to_string(), 2.0),
            ("2026-12-01".to_string(), 3.0),
        ];
        assert_eq!(
            month_ends(&d),
            vec![("2026-11".to_string(), 2.0), ("2026-12".to_string(), 3.0)]
        );
    }
}
