//! Agent execution engine: a bounded multi-step loop that lets the model call
//! MCP tools via a constrained JSON protocol, executes them (respecting
//! permissions) and feeds results back until a final answer is produced.

pub mod engine;