//! Klien Elasticsearch minimal: baca index data, dan tulis hanya ke index harga live saham.
use serde_json::{Value, json};

use crate::error::ApiError;

/// Index bersih saja — `*-raw*` dan `online-news-log-*` sengaja tidak tercakup pola ini.
pub const NEWS_INDEX: &str = "online-news-2*";
pub const SOCIAL_INDEX: &str = "social-media-2*";

#[derive(Clone)]
pub struct Es {
    http: reqwest::Client,
    host: String,
    username: String,
    password: String,
}

impl Es {
    pub fn new(http: reqwest::Client, host: String, username: String, password: String) -> Self {
        Self {
            http,
            host,
            username,
            password,
        }
    }

    pub async fn search(&self, index: &str, body: &Value) -> Result<Value, ApiError> {
        let url = format!(
            "{}/{}/_search?ignore_unavailable=true&allow_no_indices=true",
            self.host, index
        );
        let res = self
            .http
            .post(url)
            .basic_auth(&self.username, Some(&self.password))
            .json(body)
            .send()
            .await?;
        let status = res.status();
        let json: Value = res.json().await?;
        if !status.is_success() {
            let reason = json
                .pointer("/error/root_cause/0/reason")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            return Err(ApiError::Upstream(format!("ES {status}: {reason}")));
        }
        Ok(json)
    }

    /// Buat index bila belum ada (409/`resource_already_exists` dianggap sukses).
    pub async fn ensure_index(&self, index: &str, body: &Value) -> Result<(), ApiError> {
        let res = self
            .http
            .put(format!("{}/{}", self.host, index))
            .basic_auth(&self.username, Some(&self.password))
            .json(body)
            .send()
            .await?;
        let status = res.status();
        if status.is_success() {
            return Ok(());
        }
        let json: Value = res.json().await.unwrap_or(Value::Null);
        match json.pointer("/error/type").and_then(Value::as_str) {
            Some("resource_already_exists_exception") => Ok(()),
            other => Err(ApiError::Upstream(format!(
                "ES {status}: buat index {index}: {}",
                other.unwrap_or("unknown")
            ))),
        }
    }

    /// `_bulk` dengan aksi `index` (upsert berdasarkan `_id`) ke satu index; menunggu refresh
    /// agar pembacaan berikutnya langsung melihat dokumen baru.
    pub async fn bulk_index(&self, index: &str, docs: &[(String, Value)]) -> Result<(), ApiError> {
        if docs.is_empty() {
            return Ok(());
        }
        let mut body = String::new();
        for (id, doc) in docs {
            body.push_str(&json!({ "index": { "_index": index, "_id": id } }).to_string());
            body.push('\n');
            body.push_str(&doc.to_string());
            body.push('\n');
        }
        let res = self
            .http
            .post(format!("{}/_bulk?refresh=wait_for", self.host))
            .basic_auth(&self.username, Some(&self.password))
            .header("content-type", "application/x-ndjson")
            .body(body)
            .send()
            .await?;
        let status = res.status();
        let json: Value = res.json().await?;
        if !status.is_success() || json["errors"].as_bool() == Some(true) {
            let reason = json["items"]
                .as_array()
                .and_then(|items| items.iter().find_map(|i| i.pointer("/index/error/reason")))
                .or_else(|| json.pointer("/error/reason"))
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            return Err(ApiError::Upstream(format!("ES bulk {status}: {reason}")));
        }
        Ok(())
    }
}
