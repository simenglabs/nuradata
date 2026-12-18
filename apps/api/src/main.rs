mod auth;
mod config;
mod error;
mod es;
mod image;
mod netguard;
mod ratelimit;
mod routes;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{ConnectInfo, Request, State},
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use tower::limit::GlobalConcurrencyLimitLayer;
use tower_http::{
    limit::RequestBodyLimitLayer, sensitive_headers::SetSensitiveRequestHeadersLayer,
    set_header::SetResponseHeaderLayer, timeout::TimeoutLayer, trace::TraceLayer,
};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    auth::PocketBase,
    config::Config,
    error::ApiError,
    es::Es,
    image::ImageCache,
    ratelimit::{Limiter, Limits},
};

#[derive(Clone)]
pub struct AppState {
    pub es: Es,
    pub pb: PocketBase,
    pub limits: Arc<Limits>,
    pub images: Arc<ImageCache>,
}

impl AppState {
    pub fn new(cfg: &Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(5))
            .user_agent(concat!("nuradata-api/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("reqwest client");
        Self {
            es: Es::new(
                http.clone(),
                cfg.es_host.clone(),
                cfg.es_username.clone(),
                cfg.es_password.clone(),
            ),
            pb: PocketBase::new(http, cfg.pocketbase_url.clone()),
            limits: Arc::new(Limits {
                ip: Limiter::new(cfg.rate_ip_per_min, cfg.rate_ip_per_min / 4),
                auth_fail: Limiter::new(20, 10),
                data: Limiter::new(cfg.rate_data_per_min, cfg.rate_data_per_min / 4),
                image: Limiter::new(cfg.rate_image_per_min, cfg.rate_image_per_min / 4),
            }),
            images: Arc::new(ImageCache::default()),
        }
    }
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

/// Hanya GET/HEAD/OPTIONS (API baca-saja) + rate limit per IP koneksi.
async fn gatekeeper(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            [(header::ALLOW, "GET, HEAD")],
        )
            .into_response();
    }
    if req.uri().query().is_some_and(|q| q.len() > 2048) {
        return ApiError::BadRequest("query terlalu panjang".into()).into_response();
    }
    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or_else(|| "unknown".to_string(), |c| c.0.ip().to_string());
    if let Err(wait) = state.limits.ip.check(&ip) {
        tracing::warn!(%ip, "rate limit IP");
        return ApiError::RateLimited(wait).into_response();
    }
    next.run(req).await
}

fn header(name: &'static str, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(
        HeaderName::from_static(name),
        HeaderValue::from_static(value),
    )
}

fn app(state: AppState) -> Router {
    // Tanpa CORS: API dipanggil dari server SvelteKit (atau lewat proxy dev), bukan langsung dari browser.
    Router::new()
        .route("/api/health", get(health))
        .route("/api/v1/overview", get(routes::data::overview))
        .route("/api/v1/news", get(routes::data::news))
        .route("/api/v1/news/summary", get(routes::data::news_summary))
        .route("/api/v1/news/{id}/image", get(image::news_image))
        .route("/api/v1/social", get(routes::data::social))
        .route("/api/v1/social/summary", get(routes::data::social_summary))
        .route("/api/v1/entities", get(routes::data::entities))
        .route("/api/v1/geospatial", get(routes::data::geospatial))
        .layer(middleware::from_fn_with_state(state.clone(), gatekeeper))
        // Header keamanan (gambar menimpa cache-control & CSP sendiri).
        .layer(header("x-content-type-options", "nosniff"))
        .layer(header("x-frame-options", "DENY"))
        .layer(header("referrer-policy", "no-referrer"))
        .layer(header("cross-origin-resource-policy", "same-site"))
        .layer(header(
            "content-security-policy",
            "default-src 'none'; frame-ancestors 'none'",
        ))
        .layer(header("cache-control", "no-store"))
        .layer(RequestBodyLimitLayer::new(16 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(GlobalConcurrencyLimitLayer::new(256))
        .layer(TraceLayer::new_for_http())
        // Token tidak pernah tercetak di log.
        .layer(SetSensitiveRequestHeadersLayer::new([
            header::AUTHORIZATION,
            header::COOKIE,
        ]))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    // .env tunggal di root monorepo; dotenvy mencari ke folder induk.
    let _ = dotenvy::dotenv();
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = Config::from_env().unwrap_or_else(|e| panic!("konfigurasi tidak valid: {e}"));
    let addr = SocketAddr::new(cfg.host, cfg.port);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind");
    tracing::info!("api listening on http://{addr}");
    axum::serve(
        listener,
        app(AppState::new(&cfg)).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn test_state() -> AppState {
        AppState::new(&Config {
            port: 0,
            es_host: "http://127.0.0.1:9".into(),
            es_username: "u".into(),
            es_password: "p".into(),
            pocketbase_url: "http://127.0.0.1:9".into(),
            host: [127, 0, 0, 1].into(),
            rate_data_per_min: 120,
            rate_image_per_min: 600,
            rate_ip_per_min: 3000,
        })
    }

    #[tokio::test]
    async fn health_ok() {
        let res = app(test_state())
            .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), 200);
    }

    #[tokio::test]
    async fn data_requires_token() {
        for path in [
            "/api/v1/overview",
            "/api/v1/news",
            "/api/v1/news/summary",
            "/api/v1/social",
            "/api/v1/social/summary",
            "/api/v1/entities",
            "/api/v1/geospatial",
        ] {
            let res = app(test_state())
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), 401, "{path}");
        }
    }
}
