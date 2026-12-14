//! End-to-end test of the MCP STDIO client against a mock Node server.

use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::json;

use nexus_ai_lib::mcp::client::StdioSession;

fn mock_script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("mock_mcp.js")
}

#[tokio::test]
async fn stdio_initialize_discover_and_call() {
    let script = mock_script();
    assert!(script.is_file(), "mock script missing: {}", script.display());

    let session = StdioSession::spawn(
        "node",
        &[script.display().to_string()],
        &HashMap::new(),
        None,
    )
    .await
    .expect("spawn mock mcp server");

    // Handshake
    let init = session.initialize().await.expect("initialize");
    assert_eq!(init["serverInfo"]["name"], json!("mock"));

    // Discovery
    let tools = session.request("tools/list", json!({})).await.expect("tools/list");
    let arr = tools["tools"].as_array().expect("tools array");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["name"], json!("echo"));

    // Execution
    let echo = session
        .request("tools/call", json!({ "name": "echo", "arguments": { "text": "hello" } }))
        .await
        .expect("tools/call echo");
    assert_eq!(echo["content"][0]["text"], json!("hello"));

    let add = session
        .request("tools/call", json!({ "name": "add", "arguments": { "a": 2, "b": 3 } }))
        .await
        .expect("tools/call add");
    assert_eq!(add["content"][0]["text"], json!("5"));

    session.shutdown().await;
}