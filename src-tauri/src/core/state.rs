//! Application state shared across Tauri commands via `tauri::State`.

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tokio::sync::RwLock;

use crate::core::AppResult;
use crate::database;
use crate::download::DownloadManager;
use crate::inference::{InferenceManager, LlamaServer};
use crate::mcp::McpManager;
use crate::server::HttpServer;

/// All app data / runtime state.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    /// On-disk app data directory (e.g. `%APPDATA%/nexus-ai`).
    pub data_dir: PathBuf,
    pub session: Arc<SessionState>,
    /// Managed llama-server process.
    pub llama: Arc<LlamaServer>,
    /// Streaming inference runner.
    pub inference: Arc<InferenceManager>,
    /// Active model downloads (for cancellation).
    pub downloads: Arc<DownloadManager>,
    /// Optional local HTTP API server.
    pub http: Arc<HttpServer>,
    /// MCP client connections.
    pub mcp: Arc<McpManager>,
}

/// Non-database runtime state (server lifecycle, model loading, etc.).
#[derive(Default)]
pub struct SessionState {
    /// Whether the optional local HTTP server is running.
    pub http_server_running: AtomicBool,
    /// Port the HTTP server is listening on (0 = not running).
    pub http_server_port: AtomicU64,
    /// Whether a model is currently loaded in the inference engine.
    pub model_loaded: AtomicBool,
    /// Runtime settings cache (mutated on startup and by settings commands).
    pub settings: Arc<RwLock<Vec<(String, String)>>>,
}

impl AppState {
    /// Open the SQLite database and run migrations.
    pub async fn init(data_dir: PathBuf) -> AppResult<Self> {
        std::fs::create_dir_all(&data_dir)?;

        let db_path = data_dir.join("nexus-ai.db");
        let connect_options = SqliteConnectOptions::new()
            .filename(&db_path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .synchronous(sqlx::sqlite::SqliteSynchronous::Normal);

        let db = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(connect_options)
            .await?;

        database::migrate(&db).await?;

        let settings = database::load_settings(&db).await?;

        Ok(Self {
            db,
            data_dir,
            session: Arc::new(SessionState {
                settings: Arc::new(RwLock::new(settings)),
                ..Default::default()
            }),
            llama: Arc::new(LlamaServer::new()),
            inference: Arc::new(InferenceManager::new()),
            downloads: Arc::new(DownloadManager::new()),
            http: Arc::new(HttpServer::new()),
            mcp: Arc::new(McpManager::new()),
        })
    }

    /// Read a settings key from the in-memory cache.
    pub async fn get_setting(&self, key: &str) -> Option<String> {
        self.session
            .settings
            .read()
            .await
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    /// Set a setting both in the in-memory cache and in the database.
    pub async fn set_setting(&self, key: &str, value: &str) -> AppResult<()> {
        database::set_setting(&self.db, key, value).await?;
        self.session
            .settings
            .write()
            .await
            .retain(|(k, _)| k != key);
        self.session
            .settings
            .write()
            .await
            .push((key.to_string(), value.to_string()));
        Ok(())
    }
}

/// Convenience helper for thread-safe counters (used for ports, etc.).
#[allow(dead_code)]
pub fn next_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Ordering alias used by atomics.
#[allow(dead_code)]
pub const SEQ: Ordering = Ordering::SeqCst;