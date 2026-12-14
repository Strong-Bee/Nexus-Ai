//! Optional local HTTP server: an OpenAI-compatible API that proxies to the
//! configured inference endpoint. Binds to 127.0.0.1 only, disabled by default.

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde_json::json;
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;

use crate::core::{AppError, AppResult};

#[derive(Clone)]
struct ProxyState {
    upstream: String,
    upstream_key: Option<String>,
    require_auth: bool,
    auth_key: Option<String>,
    client: reqwest::Client,
}

#[derive(Default)]
pub struct HttpServer {
    running: AtomicBool,
    port: AtomicU16,
    shutdown: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
}

impl HttpServer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn port(&self) -> u16 {
        self.port.load(Ordering::SeqCst)
    }

    pub async fn start(
        self: &Arc<Self>,
        port: u16,
        upstream: String,
        upstream_key: Option<String>,
        require_auth: bool,
        auth_key: Option<String>,
    ) -> AppResult<u16> {
        if self.is_running() {
            return Ok(self.port());
        }
        let addr = format!("127.0.0.1:{port}");
        let listener = tokio::net::TcpListener::bind(&addr)
            .await
            .map_err(|e| AppError::invalid(format!("cannot bind {addr}: {e}")))?;
        let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);

        let st = Arc::new(ProxyState {
            upstream: upstream.trim_end_matches('/').to_string(),
            upstream_key,
            require_auth,
            auth_key,
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(600))
                .build()
                .unwrap_or_default(),
        });
        let app = router(st);

        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        let me = self.clone();
        tokio::spawn(async move {
            me.running.store(true, Ordering::SeqCst);
            me.port.store(actual_port, Ordering::SeqCst);
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = rx.await;
                })
                .await;
            me.running.store(false, Ordering::SeqCst);
            me.port.store(0, Ordering::SeqCst);
        });
        *self.shutdown.lock().await = Some(tx);
        Ok(actual_port)
    }

    pub async fn stop(&self) {
        if let Some(tx) = self.shutdown.lock().await.take() {
            let _ = tx.send(());
        }
    }
}

fn router(st: Arc<ProxyState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/models", get(models))
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/completions", post(completions))
        .layer(CorsLayer::permissive())
        .with_state(st)
}

fn authorized(st: &ProxyState, headers: &HeaderMap) -> bool {
    if !st.require_auth {
        return true;
    }
    let Some(expected) = &st.auth_key else {
        return true; // auth required but no key configured → allow
    };
    let provided = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.trim());
    matches!(provided, Some(k) if k == expected.as_str())
}

async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "nexus-ai" }))
}

async fn models(State(st): State<Arc<ProxyState>>, headers: HeaderMap) -> Response {
    if !authorized(&st, &headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "unauthorized" }))).into_response();
    }
    let url = format!("{}/models", st.upstream);
    let mut req = st.client.get(&url);
    if let Some(k) = &st.upstream_key {
        req = req.bearer_auth(k);
    }
    match req.send().await {
        Ok(resp) => passthrough(resp).await,
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": format!("upstream unavailable: {e}") })),
        )
            .into_response(),
    }
}

async fn chat_completions(
    State(st): State<Arc<ProxyState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    proxy_post(st, headers, body, "/chat/completions").await
}

async fn completions(
    State(st): State<Arc<ProxyState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    proxy_post(st, headers, body, "/completions").await
}

async fn proxy_post(st: Arc<ProxyState>, headers: HeaderMap, body: Bytes, path: &str) -> Response {
    if !authorized(&st, &headers) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "unauthorized" }))).into_response();
    }
    let url = format!("{}{}", st.upstream, path);
    let mut req = st
        .client
        .post(&url)
        .header("content-type", "application/json")
        .body(body.to_vec());
    if let Some(k) = &st.upstream_key {
        req = req.bearer_auth(k);
    }
    match req.send().await {
        Ok(resp) => passthrough(resp).await,
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": format!("upstream unavailable: {e}") })),
        )
            .into_response(),
    }
}

/// Stream a reqwest response back to the client, preserving status + content type.
async fn passthrough(resp: reqwest::Response) -> Response {
    let status = resp.status();
    let content_type = resp.headers().get("content-type").cloned();
    let stream = resp.bytes_stream().map(|chunk| {
        chunk.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
    });
    let body = Body::from_stream(stream);
    let mut response = Response::new(body);
    *response.status_mut() = status;
    if let Some(ct) = content_type {
        response.headers_mut().insert("content-type", ct);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(require_auth: bool, key: Option<&str>) -> ProxyState {
        ProxyState {
            upstream: "http://127.0.0.1:8080/v1".into(),
            upstream_key: None,
            require_auth,
            auth_key: key.map(|s| s.to_string()),
            client: reqwest::Client::new(),
        }
    }

    #[test]
    fn auth_disabled_allows_all() {
        let st = state(false, None);
        assert!(authorized(&st, &HeaderMap::new()));
    }

    #[test]
    fn auth_enabled_requires_bearer() {
        let st = state(true, Some("secret"));
        let mut h = HeaderMap::new();
        assert!(!authorized(&st, &h));
        h.insert("authorization", "Bearer secret".parse().unwrap());
        assert!(authorized(&st, &h));
        h.insert("authorization", "Bearer wrong".parse().unwrap());
        assert!(!authorized(&st, &h));
    }

    #[test]
    fn auth_enabled_without_key_allows() {
        let st = state(true, None);
        assert!(authorized(&st, &HeaderMap::new()));
    }
}