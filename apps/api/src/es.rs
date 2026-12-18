//! Klien Elasticsearch minimal (hanya baca).
use serde_json::Value;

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
}
