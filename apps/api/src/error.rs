use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("tidak terautentikasi")]
    Unauthorized,
    #[error("tidak diizinkan")]
    Forbidden,
    #[error("tidak ditemukan")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    /// Nilai = detik sampai boleh mencoba lagi.
    #[error("terlalu banyak permintaan, coba lagi sebentar")]
    RateLimited(u64),
    #[error("layanan data tidak tersedia")]
    Upstream(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden => StatusCode::FORBIDDEN,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Upstream(detail) => {
                // Detail hanya ke log, tidak ke klien.
                tracing::error!(%detail, "upstream error");
                StatusCode::BAD_GATEWAY
            }
        };
        let mut res = (status, Json(json!({ "error": self.to_string() }))).into_response();
        if let ApiError::RateLimited(secs) = self {
            res.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(secs));
        }
        res
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        ApiError::Upstream(e.to_string())
    }
}
