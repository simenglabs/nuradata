//! Chatbot data: `GET /api/v1/chat?q=…&context=…`.
//! Hemat token: paling banyak DUA panggilan model per pertanyaan —
//! (1) perencana memilih alat data SEKALIGUS visualnya (skema data tiap alat sudah tetap),
//! (2) penulis merangkum ringkasan padat hasil alat. Sapaan dijawab tanpa model, dan jawaban
//! untuk pertanyaan yang sama disimpan sebentar di memori.
//! Query ES tidak pernah ditulis model; alat, argumen, dan visual divalidasi di server.
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use super::chat_tools::{self, SECTORS, TOOL_SPEC, Tool};
use super::chat_visuals;
use super::*;
use crate::llm::{LlmError, Opts, Usage};

/// Batas waktu total model per pertanyaan (rute ini diberi timeout 75 detik).
const PLAN_BUDGET: Duration = Duration::from_secs(25);
const WRITE_BUDGET: Duration = Duration::from_secs(40);
const MAX_TOOLS: usize = 3;
const MAX_QUESTION: usize = 500;
const MAX_CONTEXT: usize = 300;
/// Jawaban untuk pertanyaan yang sama dipakai ulang selama ini (data berubah lambat).
const CACHE_TTL: Duration = Duration::from_secs(600);
const CACHE_MAX: usize = 200;

#[derive(Debug, Default, Deserialize)]
pub struct ChatQuery {
    pub q: Option<String>,
    /// Pertanyaan sebelumnya (ringkas) agar pertanyaan lanjutan bisa dipahami.
    pub context: Option<String>,
}

fn planner_system(today: &str) -> String {
    format!(
        "Perencana asisten data Nuradata 360 (berita online, media sosial, saham BEI). Hari ini {today}.\n\
ALAT → data:\n{TOOL_SPEC}\n\
Sektor: {}.\n\
VISUAL (tipe): line|area=tren waktu; bar=bandingkan ≤12 kategori; hbar=peringkat label panjang; \
stacked_bar=komposisi (mis. y=[pos,neu,neg]); donut=proporsi ≤8; scatter=hubungan 2 ukuran \
(x & y ukuran); table=daftar/contoh. y boleh beberapa kolom berformat sama.\n\
Aturan: pilih 1-{MAX_TOOLS} alat dan 1-{} visual yang paling menjawab; kode saham 4 huruf kapital; \
query berita 1-3 kata inti; days sesuai permintaan (bawaan 30); isi source/platform/sector/industry \
hanya bila disebut; aset paling diberitakan + sentimen → finance_mentions. data visual = \
\"<nomor alat>.<kunci>\", mis. \"1.daily\". Di luar data/sapaan: tools kosong, isi reply singkat.\n\
Balas HANYA JSON: {{\"tools\":[{{\"name\":\"\",\"args\":{{}}}}],\"visuals\":[{{\"type\":\"\",\
\"data\":\"1.daily\",\"x\":\"\",\"y\":[\"\"],\"title\":\"\",\"sort\":\"desc\",\"limit\":10}}],\"reply\":\"\"}}",
        SECTORS.join(", "),
        chat_visuals::MAX_VISUALS
    )
}

const WRITER_SYSTEM: &str = "Analis data untuk pengguna awam. Jawab HANYA dari HASIL DATA; jangan \
mengarang. Grafik sudah ditampilkan, jadi tafsirkan, jangan salin tabel. Bahasa Indonesia \
sederhana. Format: 1 kalimat jawaban langsung, lalu 2-3 poin '- ' berangka. Maks 90 kata. \
Saham: tanpa rekomendasi beli/jual.";

const SMALLTALK_REPLY: &str = "Halo! Saya asisten data Nuradata 360. Tanyakan misalnya:\n\
- Tren berita atau media sosial suatu topik (\"tren berita banjir seminggu terakhir\")\n\
- Tokoh, organisasi, atau emiten yang paling banyak dibahas\n\
- Data saham BEI (\"fundamental TLKM\", \"bandingkan BBRI dan BMRI\", \"saham bank PER di bawah 10\")";

/// Sapaan/ucapan singkat dijawab tanpa memanggil model (0 token).
pub fn is_smalltalk(q: &str) -> bool {
    const WORDS: &[&str] = &[
        "halo",
        "hallo",
        "hai",
        "hi",
        "hey",
        "hello",
        "pagi",
        "siang",
        "sore",
        "malam",
        "selamat",
        "terima",
        "kasih",
        "ya",
        "yaa",
        "makasih",
        "thanks",
        "thank",
        "you",
        "ok",
        "oke",
        "okay",
        "sip",
        "tes",
        "test",
        "assalamualaikum",
        "permisi",
        "min",
        "kak",
        "bot",
    ];
    let lower = q.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    !words.is_empty() && words.len() <= 4 && words.iter().all(|w| WORDS.contains(w))
}

static CACHE: OnceLock<Mutex<HashMap<String, (Instant, Value)>>> = OnceLock::new();

fn cache_key(question: &str, context: Option<&str>) -> String {
    format!(
        "{}|{}",
        question.to_lowercase(),
        context.unwrap_or_default()
    )
}

fn cache_get(key: &str) -> Option<Value> {
    let map = CACHE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let (at, v) = map.get(key).filter(|(at, _)| at.elapsed() < CACHE_TTL)?;
    let mut v = v.clone();
    // Dipakai ulang: tidak ada token baru yang terpakai.
    v["usage"] = json!(Usage::default());
    v["cached"] = json!(true);
    v["cached_age_s"] = json!(at.elapsed().as_secs());
    Some(v)
}

fn cache_put(key: String, v: &Value) {
    let mut map = CACHE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    map.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
    if map.len() >= CACHE_MAX
        && let Some(oldest) = map
            .iter()
            .min_by_key(|(_, (at, _))| *at)
            .map(|(k, _)| k.clone())
    {
        map.remove(&oldest);
    }
    map.insert(key, (Instant::now(), v.clone()));
}

fn clean(s: Option<String>, max: usize) -> Option<String> {
    let s: String = s?
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!s.is_empty()).then(|| s.chars().take(max).collect())
}

/// Ambil objek JSON pertama dari jawaban model (bisa dibungkus ```json … ``` atau teks lain).
pub fn extract_json(s: &str) -> Option<Value> {
    let start = s.find('{')?;
    let end = s.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&s[start..=end]).ok()
}

pub struct Plan {
    pub tools: Vec<Tool>,
    /// Spesifikasi visual dari perencana; `dataset` sudah dipetakan ke nomor alat yang dipakai.
    pub visuals: Vec<Value>,
    pub reply: Option<String>,
}

pub fn parse_plan(v: &Value) -> Plan {
    let mut tools: Vec<Tool> = vec![];
    // nomor alat versi model (1-based) → nomor setelah validasi/dedup
    let mut renumber: HashMap<usize, usize> = HashMap::new();
    for (i, t) in v["tools"].as_array().into_iter().flatten().enumerate() {
        if tools.len() == MAX_TOOLS {
            break;
        }
        let Some(tool) = chat_tools::parse_tool(t) else {
            continue;
        };
        let n = match tools.iter().position(|x| *x == tool) {
            Some(p) => p + 1,
            None => {
                tools.push(tool);
                tools.len()
            }
        };
        renumber.insert(i + 1, n);
    }
    let visuals = v["visuals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|spec| {
            let r = spec["data"].as_str().or(spec["dataset"].as_str())?;
            let (n, key) = r.split_once('.')?;
            let n = renumber.get(&n.trim().parse::<usize>().ok()?)?;
            let mut spec = spec.clone();
            spec["dataset"] = json!(format!("{n}.{}", key.trim()));
            Some(spec)
        })
        .collect();
    let reply = v["reply"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(800).collect());
    Plan {
        tools,
        visuals,
        reply,
    }
}

fn today_wib() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    crate::quotes::wib_date(now)
}

fn llm_failure(e: LlmError) -> String {
    match e {
        LlmError::NotConfigured => "Asisten AI belum aktif (LLM_KEY/LLM_MODEL kosong).".into(),
        LlmError::Auth(code) => format!("Kunci LLM ditolak ({code}); periksa LLM_KEY."),
        LlmError::DailyLimit(reset) => crate::llm::daily_limit_message(reset),
        LlmError::Exhausted(_) => {
            "Semua model AI sedang sibuk atau gagal. Coba lagi sebentar lagi.".into()
        }
    }
}

pub async fn chat(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ChatQuery>,
) -> Result<Json<Value>, ApiError> {
    guard(&state, &user, P_CHAT)?;
    let question =
        clean(q.q, MAX_QUESTION).ok_or_else(|| ApiError::BadRequest("pertanyaan kosong".into()))?;
    let context = clean(q.context, MAX_CONTEXT);
    if !state.llm.enabled() {
        return Ok(Json(json!({
            "status": "disabled",
            "message": "Asisten AI belum aktif (LLM_KEY/LLM_MODEL kosong)."
        })));
    }
    // Sapaan & jawaban tersimpan tidak memanggil model → tidak memakai jatah pertanyaan.
    if is_smalltalk(&question) {
        return Ok(Json(smalltalk()));
    }
    if let Some(v) = cache_get(&cache_key(&question, context.as_deref())) {
        return Ok(Json(v));
    }
    state
        .limits
        .chat
        .check(&user.id)
        .map_err(ApiError::RateLimited)?;
    Ok(Json(answer(&state, &question, context.as_deref()).await))
}

fn smalltalk() -> Value {
    json!({ "status": "ok", "answer": SMALLTALK_REPLY, "blocks": [], "tools": [], "usage": Usage::default() })
}

/// Jawab satu pertanyaan: rencana (+visual) → alat data → analisis. Selalu mengembalikan `status`.
pub async fn answer(state: &AppState, question: &str, context: Option<&str>) -> Value {
    if is_smalltalk(question) {
        return smalltalk();
    }
    let key = cache_key(question, context);
    if let Some(v) = cache_get(&key) {
        return v;
    }
    // 1) Rencana: alat + visual.
    let started = Instant::now();
    let user_msg = match context {
        Some(c) => format!("Sebelumnya: {c}\nPertanyaan: {question}"),
        None => format!("Pertanyaan: {question}"),
    };
    let plan_messages = [
        json!({ "role": "system", "content": planner_system(&today_wib()) }),
        json!({ "role": "user", "content": user_msg }),
    ];
    // Batas atas saja (yang ditagih hanya token terpakai); rencana 4-5 saham + visual ~450 token.
    let plan_opts = Opts {
        max_tokens: 800,
        temperature: 0.0,
        min_chars: 2,
    };
    let planned = state
        .llm
        .complete_with(&plan_messages, plan_opts, started + PLAN_BUDGET)
        .await;
    let (plan, planner_model, mut usage) = match planned {
        Ok(c) => {
            let plan = extract_json(&c.content)
                .map(|v| parse_plan(&v))
                .unwrap_or_else(|| {
                    tracing::warn!(model = %c.model, "rencana chatbot bukan JSON");
                    Plan {
                        tools: vec![],
                        visuals: vec![],
                        reply: None,
                    }
                });
            (plan, c.model, c.usage)
        }
        Err(e) => return json!({ "status": "failed", "message": llm_failure(e) }),
    };
    if plan.tools.is_empty() {
        return json!({
            "status": "ok",
            "answer": plan.reply.unwrap_or_else(|| "Maaf, pertanyaan itu belum bisa saya proses. Coba \
        ulangi dengan lebih spesifik, mis. sebut topik, rentang waktu, atau kode saham.".to_string()),
            "blocks": [],
            "tools": [],
            "model": planner_model,
            "usage": usage,
        });
    }

    // 2) Jalankan alat (paralel); dataset diberi id "<nomor alat>.<kunci>".
    let mut outputs = run_all(state, &plan.tools).await;
    for (i, (t, o)) in plan.tools.iter().zip(&mut outputs).enumerate() {
        for (d, k) in o.datasets.iter_mut().zip(chat_tools::dataset_keys(t)) {
            d.id = format!("{}.{k}", i + 1);
        }
    }
    let datasets: Vec<chat_tools::Dataset> = outputs
        .iter()
        .flat_map(|o| o.datasets.iter().cloned())
        .collect();
    let mut visuals = chat_visuals::build_all(&json!(plan.visuals), &datasets);
    let visual_source = if visuals.is_empty() {
        visuals = chat_visuals::defaults(&datasets);
        "auto"
    } else {
        "ai"
    };

    // 3) Tulis analisis dari ringkasan padat.
    let data: String = outputs
        .iter()
        .map(|o| o.summary.as_str())
        .collect::<Vec<_>>()
        .join("\n---\n");
    let write_messages = [
        json!({ "role": "system", "content": WRITER_SYSTEM }),
        json!({ "role": "user", "content": format!("{user_msg}\nHASIL DATA:\n{data}") }),
    ];
    let write_opts = Opts {
        max_tokens: 350,
        temperature: 0.3,
        min_chars: 40,
    };
    let written = state
        .llm
        .complete_with(&write_messages, write_opts, Instant::now() + WRITE_BUDGET)
        .await;

    // Urutan tampilan: angka ringkas → visual → tautan/pesan.
    let fixed: Vec<Value> = outputs.into_iter().flat_map(|o| o.blocks).collect();
    let (head, tail): (Vec<Value>, Vec<Value>) =
        fixed.into_iter().partition(|b| b["type"] == "stats");
    let blocks: Vec<Value> = head.into_iter().chain(visuals).chain(tail).collect();
    let tools: Vec<Value> = plan
        .tools
        .iter()
        .filter_map(|t| serde_json::to_value(t).ok())
        .collect();
    match written {
        Ok(c) => {
            usage = usage + c.usage;
            tracing::info!(
                prompt = usage.prompt,
                completion = usage.completion,
                "token per pertanyaan chat"
            );
            let v = json!({
                "status": "ok", "answer": c.content, "blocks": blocks, "tools": tools,
                "model": c.model, "visual_source": visual_source, "usage": usage,
            });
            cache_put(key, &v);
            v
        }
        Err(e) => json!({
            "status": "partial", "answer": null, "blocks": blocks, "tools": tools,
            "message": format!("Data berhasil diambil, tetapi analisis tidak dapat ditulis: {}", llm_failure(e)),
            "visual_source": visual_source, "usage": usage,
        }),
    }
}

/// Jalankan alat bersamaan (paling banyak `MAX_TOOLS`), urutan hasil = urutan rencana.
async fn run_all(state: &AppState, tools: &[Tool]) -> Vec<chat_tools::ToolOutput> {
    use chat_tools::run;
    match tools {
        [] => vec![],
        [a] => vec![run(state, a).await],
        [a, b] => {
            let (x, y) = tokio::join!(run(state, a), run(state, b));
            vec![x, y]
        }
        [a, b, c, ..] => {
            let (x, y, z) = tokio::join!(run(state, a), run(state, b), run(state, c));
            vec![x, y, z]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_json_from_fenced_reply() {
        let v = extract_json("Berikut:\n```json\n{\"tools\":[{\"name\":\"stock_detail\",\"args\":{\"ticker\":\"TLKM\"}}],\"reply\":\"\"}\n```").unwrap();
        let p = parse_plan(&v);
        assert_eq!(
            p.tools,
            vec![Tool::StockDetail {
                ticker: "TLKM".into()
            }]
        );
        assert!(p.reply.is_none());
        assert!(extract_json("tidak ada json").is_none());
    }

    #[test]
    fn plan_drops_invalid_and_duplicate_tools_and_caps() {
        let v = json!({ "tools": [
            { "name": "stock_detail", "args": { "ticker": "BBRI" } },
            { "name": "stock_detail", "args": { "ticker": "BBRI" } },
            { "name": "exec", "args": {} },
            { "name": "news_trend", "args": {} },
            { "name": "social_trend", "args": {} },
            { "name": "finance_mentions", "args": {} }
        ], "reply": "  " });
        let p = parse_plan(&v);
        assert_eq!(p.tools.len(), MAX_TOOLS);
        assert!(p.reply.is_none());
    }

    #[test]
    fn visual_refs_follow_kept_tools() {
        // alat ke-1 tak valid (dibuang) → alat ke-2 jadi nomor 1; rujukan ke alat buangan dibuang
        let v = json!({
            "tools": [
                { "name": "exec", "args": {} },
                { "name": "stock_detail", "args": { "ticker": "TLKM" } }
            ],
            "visuals": [
                { "type": "bar", "data": "2.annual", "x": "year", "y": ["net_income"] },
                { "type": "bar", "data": "1.annual", "x": "year", "y": ["revenue"] },
                { "type": "bar", "data": "annual" }
            ]
        });
        let p = parse_plan(&v);
        assert_eq!(p.tools.len(), 1);
        assert_eq!(p.visuals.len(), 1);
        assert_eq!(p.visuals[0]["dataset"], "1.annual");
    }

    #[test]
    fn smalltalk_needs_no_model() {
        assert!(is_smalltalk("Halo!"));
        assert!(is_smalltalk("terima kasih ya min"));
        assert!(!is_smalltalk("halo, tren berita banjir?"));
        assert!(!is_smalltalk("BBRI"));
        assert!(!is_smalltalk(""));
    }

    #[test]
    fn question_is_cleaned_and_capped() {
        assert_eq!(
            clean(Some("  halo\u{0007}   dunia \n".into()), 100).as_deref(),
            Some("halo dunia")
        );
        assert_eq!(clean(Some("   ".into()), 10), None);
        assert_eq!(
            clean(Some("x".repeat(900)), MAX_QUESTION).unwrap().len(),
            MAX_QUESTION
        );
    }
}
