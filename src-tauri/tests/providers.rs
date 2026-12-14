//! Integration tests for the provider connection probe using a local mock server.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use nexus_ai_lib::providers::probe::probe_endpoint;

/// Spawn a one-shot HTTP server on an ephemeral port that replies with `body`.
/// Returns the bound port.
fn spawn_mock_server(status_line: &'static str, body: &'static str) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            // Read the request headers (ignore the body).
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "{status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    port
}

#[tokio::test]
async fn probes_successful_models_endpoint() {
    let port = spawn_mock_server(
        "HTTP/1.1 200 OK",
        r#"{"data":[{"id":"model-a"},{"id":"model-b"}]}"#,
    );

    let result = probe_endpoint(&format!("http://127.0.0.1:{port}/v1"), None)
        .await
        .expect("probe should not error");

    assert!(result.ok, "expected ok: {:?}", result.error);
    assert_eq!(result.status, Some(200));
    assert_eq!(result.model_count, Some(2));
    assert!(result.endpoint.ends_with("/v1/models"));
}

#[tokio::test]
async fn reports_auth_failure() {
    let port = spawn_mock_server("HTTP/1.1 401 Unauthorized", r#"{"error":"invalid key"}"#);

    let result = probe_endpoint(&format!("http://127.0.0.1:{port}/v1"), Some("bad-key".into()))
        .await
        .expect("probe should not error");

    assert!(!result.ok);
    assert_eq!(result.status, Some(401));
    assert!(result.error.unwrap().contains("401"));
}

#[tokio::test]
async fn reports_unreachable_endpoint() {
    // Bind then drop to obtain a very likely-closed port.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let result = probe_endpoint(&format!("http://127.0.0.1:{port}/v1"), None)
        .await
        .expect("probe should not error");

    assert!(!result.ok);
    assert!(result.error.is_some());
}

#[tokio::test]
async fn rejects_invalid_url() {
    let err = probe_endpoint("not-a-url", None).await.unwrap_err();
    assert!(err.to_string().to_lowercase().contains("http"));
}

#[tokio::test]
async fn empty_url_is_rejected() {
    let err = probe_endpoint("   ", None).await.unwrap_err();
    assert!(err.to_string().contains("required"));
}