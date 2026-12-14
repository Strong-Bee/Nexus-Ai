//! Core error types for NEXUS AI Desktop.

use serde::{Serialize, Serializer};

use crate::database::DatabaseError;

/// Application-wide error type. Serializes to `{ "code": ..., "message": ... }`
/// so it can be surfaced cleanly to the React frontend.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[source] DatabaseError),

    #[error("sqlx error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("already exists: {0}")]
    AlreadyExists(String),

    #[error("internal error: {0}")]
    Internal(String),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct ErrPayload<'a> {
            code: &'a str,
            message: String,
        }
        let code = match self {
            AppError::Database(_) => "database",
            AppError::Sqlx(_) => "sqlx",
            AppError::Io(_) => "io",
            AppError::InvalidArgument(_) => "invalid_argument",
            AppError::NotFound(_) => "not_found",
            AppError::AlreadyExists(_) => "already_exists",
            AppError::Internal(_) => "internal",
        };
        serializer.serialize_some(&ErrPayload {
            code,
            message: self.to_string(),
        })
    }
}

impl AppError {
    /// Convenience constructor for invalid arguments.
    pub fn invalid<T: Into<String>>(msg: T) -> Self {
        AppError::InvalidArgument(msg.into())
    }

    /// Convenience constructor for not-found errors.
    pub fn not_found<T: Into<String>>(msg: T) -> Self {
        AppError::NotFound(msg.into())
    }
}

/// Alias used across command handlers and services.
pub type AppResult<T> = Result<T, AppError>;