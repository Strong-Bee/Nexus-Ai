//! MCP client subsystem: STDIO and Streamable HTTP transports, connection
//! management, tool/resource/prompt discovery and tool execution.

pub mod client;
pub mod http;

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::sync::Mutex;

use crate::core::{AppError, AppResult};
use crate::database::models::McpServer;

use client::StdioSession;
use http::HttpSession;

pub enum Session {
    Stdio(StdioSession),
    Http(HttpSession),
}

impl Session {
    async fn request(&self, method: &str, params: Value) -> AppResult<Value> {
        match self {
            Session::Stdio(s) => s.request(method, params).await,
            Session::Http(s) => s.request(method, params).await,
        }
    }
    async fn initialize(&self) -> AppResult<Value> {
        match self {
            Session::Stdio(s) => s.initialize().await,
            Session::Http(s) => s.initialize().await,
        }
    }
    async fn shutdown(&self) {
        match self {
            Session::Stdio(s) => s.shutdown().await,
            Session::Http(s) => s.shutdown().await,
        }
    }
    async fn server_info(&self) -> Value {
        match self {
            Session::Stdio(s) => s.server_info.lock().await.clone(),
            Session::Http(s) => s.server_info.lock().await.clone(),
        }
    }
}

pub struct McpConnection {
    pub session: Session,
    pub tools: Mutex<Vec<Value>>,
    pub resources: Mutex<Vec<Value>>,
    pub prompts: Mutex<Vec<Value>>,
}

fn parse_json_arg(s: &Option<String>, default: Value) -> Value {
    match s {
        Some(text) if !text.trim().is_empty() => {
            serde_json::from_str(text).unwrap_or(default)
        }
        _ => default,
    }
}

#[derive(Default)]
pub struct McpManager {
    connections: Mutex<HashMap<String, Arc<McpConnection>>>,
}

impl McpManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn is_connected(&self, id: &str) -> bool {
        self.connections.lock().await.contains_key(id)
    }

    /// Connect to a server and perform discovery.
    pub async fn connect(&self, server: &McpServer) -> AppResult<Value> {
        if self.is_connected(&server.id).await {
            return self.info(&server.id).await;
        }

        let session = match server.transport.as_str() {
            "stdio" => {
                let command = server
                    .command
                    .clone()
                    .filter(|c| !c.trim().is_empty())
                    .ok_or_else(|| AppError::invalid("stdio server requires a command"))?;
                let args_value = parse_json_arg(&server.args, json!([]));
                let args: Vec<String> = args_value
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default();
                let env_value = parse_json_arg(&server.env, json!({}));
                let mut env = HashMap::new();
                if let Some(obj) = env_value.as_object() {
                    for (k, v) in obj {
                        if let Some(s) = v.as_str() {
                            env.insert(k.clone(), s.to_string());
                        }
                    }
                }
                Session::Stdio(
                    StdioSession::spawn(&command, &args, &env, server.working_dir.as_deref()).await?,
                )
            }
            "http" | "sse" => {
                let url = server
                    .url
                    .clone()
                    .filter(|u| !u.trim().is_empty())
                    .ok_or_else(|| AppError::invalid("HTTP server requires a URL"))?;
                Session::Http(HttpSession::new(&url))
            }
            other => return Err(AppError::invalid(format!("unsupported transport: {other}"))),
        };

        // Handshake
        if let Err(e) = session.initialize().await {
            session.shutdown().await;
            return Err(e);
        }

        let conn = Arc::new(McpConnection {
            session,
            tools: Mutex::new(Vec::new()),
            resources: Mutex::new(Vec::new()),
            prompts: Mutex::new(Vec::new()),
        });

        // Discovery (best-effort per capability).
        if let Ok(result) = conn.session.request("tools/list", json!({})).await {
            if let Some(items) = result.get("tools").and_then(|t| t.as_array()) {
                *conn.tools.lock().await = items.clone();
            }
        }
        if let Ok(result) = conn.session.request("resources/list", json!({})).await {
            if let Some(items) = result.get("resources").and_then(|t| t.as_array()) {
                *conn.resources.lock().await = items.clone();
            }
        }
        if let Ok(result) = conn.session.request("prompts/list", json!({})).await {
            if let Some(items) = result.get("prompts").and_then(|t| t.as_array()) {
                *conn.prompts.lock().await = items.clone();
            }
        }

        let server_info = conn.session.server_info().await;
        let tools = conn.tools.lock().await.clone();
        let resources = conn.resources.lock().await.clone();
        let prompts = conn.prompts.lock().await.clone();
        let info = json!({
            "connected": true,
            "serverInfo": server_info,
            "tools": tools,
            "resources": resources,
            "prompts": prompts,
        });

        self.connections.lock().await.insert(server.id.clone(), conn);
        Ok(info)
    }

    pub async fn disconnect(&self, id: &str) {
        if let Some(conn) = self.connections.lock().await.remove(id) {
            conn.session.shutdown().await;
        }
    }

    pub async fn info(&self, id: &str) -> AppResult<Value> {
        let conn = self
            .connections
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::not_found(format!("MCP server {id} is not connected")))?;
        let server_info = conn.session.server_info().await;
        let tools = conn.tools.lock().await.clone();
        let resources = conn.resources.lock().await.clone();
        let prompts = conn.prompts.lock().await.clone();
        Ok(json!({
            "connected": true,
            "serverInfo": server_info,
            "tools": tools,
            "resources": resources,
            "prompts": prompts,
        }))
    }

    pub async fn tools(&self, id: &str) -> AppResult<Vec<Value>> {
        let conn = self
            .connections
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::not_found(format!("MCP server {id} is not connected")))?;
        let tools = conn.tools.lock().await.clone();
        Ok(tools)
    }

    /// All tools across connected servers as `(server_id, tool)` pairs.
    pub async fn connected_tools(&self) -> Vec<(String, Value)> {
        let conns = self.connections.lock().await;
        let mut out = Vec::new();
        for (id, conn) in conns.iter() {
            let tools = conn.tools.lock().await;
            for t in tools.iter() {
                out.push((id.clone(), t.clone()));
            }
        }
        out
    }

    /// Execute a tool on a connected server.
    pub async fn call_tool(&self, id: &str, name: &str, arguments: Value) -> AppResult<Value> {
        let conn = self
            .connections
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::not_found(format!("MCP server {id} is not connected")))?;
        conn.session
            .request(
                "tools/call",
                json!({ "name": name, "arguments": arguments }),
            )
            .await
    }

    pub async fn shutdown_all(&self) {
        let mut map = self.connections.lock().await;
        for (_, conn) in map.drain() {
            conn.session.shutdown().await;
        }
    }
}