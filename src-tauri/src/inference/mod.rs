//! Inference subsystem: llama-server lifecycle, GGUF parsing, OpenAI client,
//! and the streaming runner.

pub mod client;
pub mod gguf;
pub mod manager;
pub mod server;

pub use manager::{GenerationState, InferenceConfig, InferenceManager};
pub use server::{ServerConfig, ServerStatus, LlamaServer};