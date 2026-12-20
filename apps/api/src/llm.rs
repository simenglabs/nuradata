//! Klien LLM berformat OpenAI (`{LLM_HOST}/chat/completions`) dengan fallback otomatis ke model
//! berikutnya bila satu model gagal (rate limit, error, jawaban kosong).
//! - Host lain (mis. gateway internal): model = daftar `LLM_MODEL` (dipisah koma), berurutan.
//! - Host OpenRouter: hanya model gratis; daftar dilengkapi katalog model gratis + router gratis.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use serde::Serialize;
use serde_json::{Value, json};

/// Host bawaan bila `LLM_HOST` kosong.
pub const DEFAULT_HOST: &str = "https://openrouter.ai/api/v1";
/// Router gratis OpenRouter: dipakai paling akhir (memilih sendiri model gratis yang tersedia).
const FREE_ROUTER: &str = "openrouter/free";
/// Urutan bawaan dari uji Desember 2026 (mutu Bahasa Indonesia + kecepatan).
/// Model yang tidak lagi ada di katalog dilewati; model gratis baru otomatis ikut di belakang.
const DEFAULT_PREFERRED: &[&str] = &[
    "nvidia/nemotron-3.5-super-vl:free",
    "nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free",
    "z-ai/glm-5.3:free",
    "google/gemma-4-31b-it:free",
    "nvidia/nemotron-3-ultra-550b-a55b:free",
    "prime-intellect/intellect-4:free",
    "google/gemma-4-26b-a4b-it:free",
];
/// Bukan model teks percakapan umum, atau terlalu kecil untuk analisis.
const EXCLUDE: &[&str] = &["lyria", "toolcall", "1.7b", "guard"];
const MIN_CONTEXT: u64 = 32_000;
const CATALOG_TTL: Duration = Duration::from_secs(6 * 3600);
const MAX_ATTEMPTS: usize = 6;
const ATTEMPT_TIMEOUT: Duration = Duration::from_secs(30);
/// Jangan mulai percobaan baru bila sisa waktu kurang dari ini.
const MIN_ATTEMPT_BUDGET: Duration = Duration::from_secs(6);

/// Pengaturan satu panggilan model.
#[derive(Debug, Clone, Copy)]
pub struct Opts {
    pub max_tokens: u32,
    pub temperature: f64,
    /// Jawaban lebih pendek dari ini dianggap gagal (mis. terpotong).
    pub min_chars: usize,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            max_tokens: 1800,
            temperature: 0.3,
            min_chars: 80,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Attempt {
    pub model: String,
    pub error: String,
}

#[derive(Debug)]
pub struct Completion {
    pub content: String,
    /// Model yang benar-benar menjawab (router bisa memilih model lain).
    pub model: String,
    pub attempts: Vec<Attempt>,
    /// Token yang dipakai (masukan, keluaran), bila dilaporkan penyedia.
    pub usage: Usage,
}

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq)]
pub struct Usage {
    pub prompt: u64,
    pub completion: u64,
}

impl Usage {
    pub fn of(v: &Value) -> Self {
        let n = |k: &str| {
            v.pointer(&format!("/usage/{k}"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        Self {
            prompt: n("prompt_tokens"),
            completion: n("completion_tokens"),
        }
    }
    pub fn total(self) -> u64 {
        self.prompt + self.completion
    }
}

impl std::ops::Add for Usage {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            prompt: self.prompt + o.prompt,
            completion: self.completion + o.completion,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("OPENROUTER_KEY belum diisi")]
    NotConfigured,
    #[error("semua model gagal")]
    Exhausted(Vec<Attempt>),
    #[error("key LLM ditolak ({0})")]
    Auth(u16),
    /// Kuota harian model gratis akun habis (berlaku untuk SEMUA model gratis).
    /// Isinya: waktu reset (epoch detik), bila diketahui.
    #[error("kuota harian model gratis habis")]
    DailyLimit(Option<u64>),
}

/// Pesan untuk kuota harian model gratis yang habis.
pub fn daily_limit_message(reset: Option<u64>) -> String {
    let when = reset
        .map(|r| {
            let t = crate::quotes::wib_time(r as i64);
            format!(" Kuota pulih sekitar {t} WIB.")
        })
        .unwrap_or_default();
    format!(
        "Kuota harian model AI gratis OpenRouter (50 permintaan/hari) sudah habis.{when} Tambah minimal 10 kredit di OpenRouter untuk menaikkan batas menjadi 1.000 permintaan/hari."
    )
}

/// Kunci cooldown khusus untuk kuota harian akun.
const DAILY_KEY: &str = "__free_daily__";

/// Deteksi error kuota harian model gratis OpenRouter; kembalikan waktu reset (epoch detik).
pub fn daily_limit_reset(v: &Value) -> Option<Option<u64>> {
    let e = v.get("error")?;
    let msg = e["message"].as_str().unwrap_or_default();
    let src = e.pointer("/metadata/limit_source").and_then(Value::as_str);
    if !msg.contains("free-models-per-day") && src != Some("openrouter_free_tier_daily") {
        return None;
    }
    let reset = e
        .pointer("/metadata/headers/X-RateLimit-Reset")
        .and_then(|r| {
            r.as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .or_else(|| r.as_u64())
        })
        .map(|ms| ms / 1000);
    Some(reset)
}

pub struct Llm {
    http: reqwest::Client,
    /// Basis URL API berformat OpenAI, tanpa garis miring akhir.
    host: String,
    /// Perilaku khusus OpenRouter (katalog model gratis, kuota harian).
    openrouter: bool,
    key: Option<String>,
    preferred: Vec<String>,
    catalog: Mutex<Option<(Instant, Vec<String>)>>,
    /// Model yang baru gagal diistirahatkan sampai waktu ini.
    cooldown: Mutex<HashMap<String, Instant>>,
    daily_reset: Mutex<Option<u64>>,
}

/// Model gratis berkemampuan teks dari respons `GET /models`, urut konteks terbesar.
pub fn parse_catalog(v: &Value) -> Vec<String> {
    let mut out: Vec<(String, u64)> = v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let id = m["id"].as_str()?;
            let p = &m["pricing"];
            let zero = |k: &str| p[k].as_str().is_some_and(|s| s.parse::<f64>() == Ok(0.0));
            let free = id.ends_with(":free") || (zero("prompt") && zero("completion"));
            let has = |k: &str| {
                m["architecture"][k]
                    .as_array()
                    .is_none_or(|a| a.iter().any(|x| x == "text"))
            };
            let ctx = m["context_length"].as_u64().unwrap_or(0);
            let lower = id.to_ascii_lowercase();
            let ok = free
                && has("input_modalities")
                && has("output_modalities")
                && ctx >= MIN_CONTEXT
                && !lower.starts_with('~')
                && id != FREE_ROUTER
                && !EXCLUDE.iter().any(|x| lower.contains(x));
            ok.then(|| (id.to_string(), ctx))
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out.into_iter().map(|m| m.0).collect()
}

/// Urutan coba: pilihan (yang masih ada di katalog) → sisa katalog → router gratis.
/// Tanpa katalog (gagal dimuat), pilihan dipakai apa adanya.
pub fn order_models(preferred: &[String], catalog: Option<&[String]>) -> Vec<String> {
    let mut out: Vec<String> = match catalog {
        Some(cat) => preferred
            .iter()
            .filter(|m| cat.contains(m))
            .chain(cat.iter().filter(|m| !preferred.contains(m)))
            .cloned()
            .collect(),
        None => preferred.to_vec(),
    };
    out.retain(|m| m != FREE_ROUTER);
    out.push(FREE_ROUTER.to_string());
    out
}

/// Isi jawaban tanpa blok `<think>…</think>` dari model reasoning.
pub fn extract_content(v: &Value, min_chars: usize) -> Option<String> {
    let raw = v.pointer("/choices/0/message/content")?.as_str()?;
    let mut s = raw.to_string();
    while let (Some(a), Some(b)) = (s.find("<think>"), s.find("</think>")) {
        if b < a {
            break;
        }
        s.replace_range(a..b + "</think>".len(), "");
    }
    let s = s.trim();
    // Jawaban terlalu pendek dianggap gagal (mis. terpotong oleh token reasoning).
    (s.chars().count() >= min_chars).then(|| s.to_string())
}

impl Llm {
    pub fn new(
        http: reqwest::Client,
        host: &str,
        key: Option<String>,
        preferred: Vec<String>,
    ) -> Self {
        let host = host.trim().trim_end_matches('/');
        let host = if host.is_empty() { DEFAULT_HOST } else { host }.to_string();
        let openrouter = host.contains("openrouter.ai");
        let preferred = if preferred.is_empty() && openrouter {
            DEFAULT_PREFERRED.iter().map(|s| s.to_string()).collect()
        } else {
            preferred
        };
        Self {
            http,
            host,
            openrouter,
            key,
            preferred,
            catalog: Mutex::default(),
            cooldown: Mutex::default(),
            daily_reset: Mutex::default(),
        }
    }

    /// Aktif bila ada key dan (untuk host non-OpenRouter) minimal satu model.
    pub fn enabled(&self) -> bool {
        self.key.is_some() && (self.openrouter || !self.preferred.is_empty())
    }

    async fn catalog(&self) -> Option<Vec<String>> {
        if let Some((at, list)) = self
            .catalog
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            && at.elapsed() < CATALOG_TTL
        {
            return Some(list.clone());
        }
        let res = self
            .http
            .get(format!("{}/models", self.host))
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .ok()?;
        let v: Value = res.json().await.ok()?;
        let list = parse_catalog(&v);
        if list.is_empty() {
            return None;
        }
        *self.catalog.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((Instant::now(), list.clone()));
        Some(list)
    }

    fn cooling(&self, model: &str) -> bool {
        self.cooldown
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(model)
            .is_some_and(|until| Instant::now() < *until)
    }

    fn rest(&self, model: &str, for_: Duration) {
        self.cooldown
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(model.to_string(), Instant::now() + for_);
    }

    /// Coba model satu per satu sampai ada jawaban, dalam batas `deadline`.
    pub async fn complete(
        &self,
        system: &str,
        user: &str,
        deadline: Instant,
    ) -> Result<Completion, LlmError> {
        let messages = vec![
            json!({ "role": "system", "content": system }),
            json!({ "role": "user", "content": user }),
        ];
        self.complete_with(&messages, Opts::default(), deadline)
            .await
    }

    /// Seperti `complete`, dengan riwayat pesan dan pengaturan sendiri.
    pub async fn complete_with(
        &self,
        messages: &[Value],
        opts: Opts,
        deadline: Instant,
    ) -> Result<Completion, LlmError> {
        let key = self.key.as_deref().ok_or(LlmError::NotConfigured)?;
        if !self.enabled() {
            return Err(LlmError::NotConfigured);
        }
        if self.cooling(DAILY_KEY) {
            return Err(LlmError::DailyLimit(
                *self.daily_reset.lock().unwrap_or_else(|e| e.into_inner()),
            ));
        }
        let models = if self.openrouter {
            let catalog = self.catalog().await;
            order_models(&self.preferred, catalog.as_deref())
        } else {
            self.preferred.clone()
        };
        let mut attempts: Vec<Attempt> = Vec::new();
        for model in models
            .iter()
            .filter(|m| !self.cooling(m))
            .take(MAX_ATTEMPTS)
        {
            let left = deadline.saturating_duration_since(Instant::now());
            if left < MIN_ATTEMPT_BUDGET {
                attempts.push(Attempt {
                    model: model.clone(),
                    error: "waktu habis".into(),
                });
                break;
            }
            let mut body = json!({
                "model": model,
                "messages": messages,
                "temperature": opts.temperature,
                "max_tokens": opts.max_tokens,
            });
            // Matikan mode berpikir: token berpikir tetap ditagih & bisa menghabiskan max_tokens.
            // OpenRouter: `reasoning.enabled=false`. Gateway OpenAI-compatible (vLLM/LiteLLM):
            // hanya `reasoning_effort: "none"` yang benar-benar mematikannya (teruji Des 2026:
            // keluaran 84 → 50 token, tanpa teks berpikir).
            if self.openrouter {
                body["reasoning"] = json!({ "enabled": false });
            } else {
                body["reasoning_effort"] = json!("none");
            }
            let sent = self
                .http
                .post(format!("{}/chat/completions", self.host))
                .bearer_auth(key)
                .header("x-title", "Nuradata 360")
                .timeout(left.min(ATTEMPT_TIMEOUT))
                .json(&body)
                .send()
                .await;
            let fail = |attempts: &mut Vec<Attempt>, error: String| {
                tracing::warn!(%model, %error, "model LLM gagal, coba berikutnya");
                attempts.push(Attempt {
                    model: model.clone(),
                    error,
                });
            };
            let res = match sent {
                Ok(r) => r,
                Err(e) => {
                    self.rest(model, Duration::from_secs(60));
                    fail(
                        &mut attempts,
                        if e.is_timeout() {
                            "timeout".into()
                        } else {
                            "koneksi gagal".into()
                        },
                    );
                    continue;
                }
            };
            let status = res.status().as_u16();
            if (401..=403).contains(&status) {
                return Err(LlmError::Auth(status));
            }
            let v: Value = match res.json().await {
                Ok(v) => v,
                Err(_) => {
                    fail(&mut attempts, format!("HTTP {status}: respons tak terbaca"));
                    continue;
                }
            };
            // OpenRouter bisa membalas 200 dengan objek error dari penyedia.
            if let Some(reset) = daily_limit_reset(&v).filter(|_| self.openrouter) {
                // Kuota akun habis: model lain pasti ditolak juga → berhenti sampai reset.
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let wait = reset
                    .map_or(3600, |r| r.saturating_sub(now))
                    .clamp(60, 86_400);
                self.rest(DAILY_KEY, Duration::from_secs(wait));
                *self.daily_reset.lock().unwrap_or_else(|e| e.into_inner()) = reset;
                tracing::warn!(wait_s = wait, "kuota harian model gratis OpenRouter habis");
                return Err(LlmError::DailyLimit(reset));
            }
            let err = v.get("error").filter(|e| !e.is_null());
            if status >= 400 || err.is_some() {
                let code = err
                    .and_then(|e| e["code"].as_u64())
                    .unwrap_or(u64::from(status));
                // Rate limit: istirahat singkat; error lain (model rusak/hilang): lebih lama.
                self.rest(
                    model,
                    Duration::from_secs(if code == 429 { 90 } else { 600 }),
                );
                fail(&mut attempts, format!("HTTP {code}"));
                continue;
            }
            match extract_content(&v, opts.min_chars) {
                Some(content) => {
                    let usage = Usage::of(&v);
                    tracing::info!(%model, prompt = usage.prompt, completion = usage.completion, "token LLM");
                    return Ok(Completion {
                        content,
                        model: v["model"].as_str().unwrap_or(model).to_string(),
                        attempts,
                        usage,
                    });
                }
                None => {
                    self.rest(model, Duration::from_secs(300));
                    fail(&mut attempts, "jawaban kosong".into());
                }
            }
        }
        Err(LlmError::Exhausted(attempts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keeps_free_text_models_only() {
        let v = json!({ "data": [
            { "id": "a/big:free", "context_length": 200000, "pricing": { "prompt": "0", "completion": "0" },
              "architecture": { "input_modalities": ["text", "image"], "output_modalities": ["text"] } },
            { "id": "b/paid", "context_length": 900000, "pricing": { "prompt": "0.000001", "completion": "0.000002" } },
            { "id": "google/lyria-4", "context_length": 1000000, "pricing": { "prompt": "0", "completion": "0" } },
            { "id": "c/small:free", "context_length": 8000, "pricing": {} },
            { "id": "d/audio:free", "context_length": 64000, "pricing": {},
              "architecture": { "input_modalities": ["text"], "output_modalities": ["audio"] } },
            { "id": "~z/latest:free", "context_length": 64000, "pricing": {} },
            { "id": "openrouter/free", "context_length": 200000, "pricing": { "prompt": "0", "completion": "0" } },
            { "id": "e/mid:free", "context_length": 64000, "pricing": {} }
        ] });
        assert_eq!(parse_catalog(&v), vec!["a/big:free", "e/mid:free"]);
    }

    #[test]
    fn order_prefers_listed_then_catalog_then_router() {
        let pref = vec!["x:free".to_string(), "gone:free".to_string()];
        let cat = vec!["y:free".to_string(), "x:free".to_string()];
        assert_eq!(
            order_models(&pref, Some(&cat)),
            vec!["x:free", "y:free", FREE_ROUTER]
        );
        assert_eq!(
            order_models(&pref, None),
            vec!["x:free", "gone:free", FREE_ROUTER]
        );
    }

    #[test]
    fn content_strips_thinking_and_rejects_empty() {
        let long = "Analisis ".repeat(20);
        let v = json!({ "choices": [{ "message": { "content": format!("<think>hmm</think>\n{long}") } }] });
        assert_eq!(extract_content(&v, 80).unwrap(), long.trim());
        let empty = json!({ "choices": [{ "message": { "content": "" } }] });
        assert!(extract_content(&empty, 80).is_none());
        assert!(extract_content(&json!({}), 80).is_none());
        let short = json!({ "choices": [{ "message": { "content": "{\"tools\":[]}" } }] });
        assert!(extract_content(&short, 80).is_none());
        assert!(extract_content(&short, 2).is_some());
    }

    #[tokio::test]
    async fn without_key_is_not_configured() {
        let or = Llm::new(reqwest::Client::new(), "", None, vec![]);
        assert!(!or.enabled());
        // host non-OpenRouter tanpa daftar model = nonaktif walau key ada
        let custom = Llm::new(
            reqwest::Client::new(),
            "https://llm.example/v1/",
            Some("k".into()),
            vec![],
        );
        assert!(!custom.enabled());
        assert_eq!(custom.host, "https://llm.example/v1");
        let custom = Llm::new(
            reqwest::Client::new(),
            "https://llm.example/v1",
            Some("k".into()),
            vec!["m".into()],
        );
        assert!(custom.enabled() && !custom.openrouter);
        let r = or
            .complete("s", "u", Instant::now() + Duration::from_secs(5))
            .await;
        assert!(matches!(r, Err(LlmError::NotConfigured)));
    }

    #[test]
    fn detects_free_daily_limit() {
        let v = json!({ "error": { "message": "Rate limit exceeded: free-models-per-day. Add 10 credits",
            "code": 429, "metadata": { "headers": { "X-RateLimit-Reset": "1797811200000" },
            "limit_source": "openrouter_free_tier_daily" } } });
        assert_eq!(daily_limit_reset(&v), Some(Some(1_797_811_200)));
        let other = json!({ "error": { "message": "Provider returned error", "code": 429 } });
        assert_eq!(daily_limit_reset(&other), None);
    }
}
