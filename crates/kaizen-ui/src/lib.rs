use axum::{
    body::Body,
    extract::State,
    http::{header, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use futures_util::stream;
use futures_util::StreamExt as _;
use serde_json::json;
use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    readonly: bool,
}

/// Builds the kaizen-ui router.
///
/// Exposes:
/// - `GET /api/health`
/// - `GET /api/status`
/// - `GET /api/events` (SSE)
pub fn build_router(readonly: bool) -> Router {
    let state = Arc::new(AppState { readonly });
    Router::new()
        .route("/api/health", get(health))
        .route("/api/status", get(status))
        .route("/api/events", get(sse_events))
        .fallback(fallback_handler)
        .with_state(state)
}

/// Returns the loopback-only bind address. Never binds to non-loopback interfaces.
pub fn bind_addr(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port)
}

async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok"}))
}

async fn status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(json!({
        "mode": "shadow",
        "readonly": state.readonly,
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn sse_events() -> Response {
    // Fixed JSON shape as required by contract.
    let payload = "data: {\"type\":\"hello\",\"mode\":\"shadow\"}\n\n".to_string();
    let first = stream::once(async move { Ok::<_, Infallible>(payload) });
    // Keep the connection open after the initial event.
    let keep_open = stream::pending::<Result<String, Infallible>>();
    let body_stream = first.chain(keep_open);
    let body = Body::from_stream(body_stream);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/event-stream")
        .header(header::CACHE_CONTROL, "no-cache")
        .header(header::CONNECTION, "keep-alive")
        .body(body)
        .unwrap()
}

async fn fallback_handler(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
) -> impl IntoResponse {
    let path = uri.path();
    if state.readonly && method == Method::POST && path.starts_with("/api/memory/") {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": "READONLY_MODE"})),
        );
    }
    (StatusCode::NOT_FOUND, Json(json!({"error": "NOT_FOUND"})))
}

/// Serve the kaizen-ui on 127.0.0.1 only.
pub async fn serve(port: u16, readonly: bool) -> Result<(), String> {
    let addr = bind_addr(port);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("bind failed: {e}"))?;
    axum::serve(listener, build_router(readonly))
        .await
        .map_err(|e| format!("serve failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;
    use tokio::time::{timeout, Duration as TokioDuration};

    async fn spawn_test_server(readonly: bool) -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test listener");
        let addr = listener.local_addr().expect("local addr");
        tokio::spawn(async move {
            axum::serve(listener, build_router(readonly))
                .await
                .expect("serve");
        });
        // give server a moment to be ready
        tokio::task::yield_now().await;
        addr
    }

    async fn http_request(addr: SocketAddr, req: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(addr).await.expect("connect");
        stream
            .write_all(req.as_bytes())
            .await
            .expect("write request");
        // shutdown write side to signal EOF for simple servers
        stream.shutdown().await.expect("shutdown write");

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await.expect("read response");
        let resp = String::from_utf8_lossy(&buf).to_string();

        let status_line = resp.lines().next().unwrap_or("");
        let status_code = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);

        let body = resp.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        (status_code, body)
    }

    #[test]
    fn bind_addr_is_loopback_only() {
        let addr = bind_addr(3131);
        assert_eq!(addr.ip(), IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(addr.port(), 3131);
        assert!(addr.ip().is_loopback());
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let addr = spawn_test_server(false).await;
        let req = format!(
            "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            addr.port()
        );
        let (status, body) = http_request(addr, &req).await;
        assert_eq!(status, 200);
        let v: serde_json::Value = serde_json::from_str(body.trim()).expect("json body");
        assert_eq!(v["status"], "ok");
    }

    #[tokio::test]
    async fn readonly_blocks_mutation() {
        let addr = spawn_test_server(true).await;
        let body_content = r#"{"key":"value"}"#;
        let req = format!(
            "POST /api/memory/put HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            addr.port(),
            body_content.len(),
            body_content
        );
        let (status, body) = http_request(addr, &req).await;
        assert_eq!(status, 403);
        let v: serde_json::Value = serde_json::from_str(body.trim()).expect("json body");
        assert_eq!(v["error"], "READONLY_MODE");
    }

    #[tokio::test]
    async fn sse_events_emits_hello_and_keeps_open() {
        let addr = spawn_test_server(false).await;
        let mut stream = TcpStream::connect(addr).await.expect("connect");
        let req = format!(
            "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAccept: text/event-stream\r\nConnection: keep-alive\r\n\r\n",
            addr.port()
        );
        stream.write_all(req.as_bytes()).await.expect("write");

        let mut buf = Vec::new();
        let deadline = tokio::time::Instant::now() + TokioDuration::from_secs(2);
        loop {
            let mut chunk = [0u8; 1024];
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            assert!(
                !remaining.is_zero(),
                "timeout waiting for SSE hello event, got: {}",
                String::from_utf8_lossy(&buf)
            );
            let n = timeout(remaining, stream.read(&mut chunk))
                .await
                .expect("sse should send data")
                .expect("read ok");
            if n == 0 {
                panic!(
                    "SSE connection closed before hello event, got: {}",
                    String::from_utf8_lossy(&buf)
                );
            }
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).to_string();
            if text.contains("data: {\"type\":\"hello\",\"mode\":\"shadow\"}") {
                assert!(text.contains("HTTP/1.1 200"));
                assert!(text
                    .to_lowercase()
                    .contains("content-type: text/event-stream"));
                break;
            }
        }

        // Connection should remain open (no EOF shortly after first event).
        let mut extra = [0u8; 64];
        let read_more = timeout(TokioDuration::from_millis(300), stream.read(&mut extra)).await;
        match read_more {
            Err(_) => {} // timeout => still open, good
            Ok(Ok(0)) => panic!("SSE connection closed unexpectedly"),
            Ok(Ok(_)) => {} // keep-alive or extra bytes is also fine
            Ok(Err(e)) => panic!("read error: {e}"),
        }
    }
}
