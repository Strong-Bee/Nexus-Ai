//! Core module: application state and error types.

pub mod error;
pub mod state;

pub use error::{AppError, AppResult};
pub use state::{next_id, AppState};