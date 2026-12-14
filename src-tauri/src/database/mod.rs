//! Database module: connection, migrations, and repository helpers.

pub mod models;
pub mod repo;

use sqlx::sqlite::SqlitePool;
use sqlx::migrate::Migrator;
use std::path::Path;

use crate::core::{AppError, AppResult};

/// Embedded migration files (from `src-tauri/migrations`).
pub static MIGRATOR: Migrator = sqlx::migrate!();

/// Error type specific to the database layer.
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("{0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),

    #[error("not found: {0}")]
    NotFound(String),
}

impl From<DatabaseError> for AppError {
    fn from(e: DatabaseError) -> Self {
        match e {
            DatabaseError::Sqlx(e) => AppError::Sqlx(e),
            DatabaseError::Migrate(e) => {
                AppError::Internal(format!("database migration failed: {e}"))
            }
            DatabaseError::NotFound(m) => AppError::NotFound(m),
        }
    }
}

/// Run all pending migrations against the given pool.
pub async fn migrate(pool: &SqlitePool) -> AppResult<()> {
    MIGRATOR
        .run(pool)
        .await
        .map_err(DatabaseError::Migrate)?;
    Ok(())
}

/// Load all key/value settings from the `user_settings` table.
pub async fn load_settings(pool: &SqlitePool) -> AppResult<Vec<(String, String)>> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT key, value FROM user_settings ORDER BY key",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Upsert a single setting.
pub async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO user_settings (key, value, updated_at)
         VALUES (?, ?, CURRENT_TIMESTAMP)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value,
                                         updated_at = CURRENT_TIMESTAMP",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Get a single setting with a default fallback.
pub async fn get_setting(
    pool: &SqlitePool,
    key: &str,
    default: &str,
) -> AppResult<String> {
    let row = sqlx::query_scalar::<_, String>(
        "SELECT value FROM user_settings WHERE key = ?",
    )
    .bind(key)
    .fetch_optional(pool)
    .await?;
    Ok(row.unwrap_or_else(|| default.to_string()))
}

/// Delete a setting.
pub async fn delete_setting(pool: &SqlitePool, key: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM user_settings WHERE key = ?")
        .bind(key)
        .execute(pool)
        .await?;
    Ok(())
}

/// Ensure the database file exists at the given path (used for exports/backups).
#[allow(dead_code)]
pub fn db_path_exists(data_dir: &Path) -> bool {
    data_dir.join("nexus-ai.db").exists()
}