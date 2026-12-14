//! Provider commands: connection testing against OpenAI-compatible endpoints.
//!
//! Full provider management (CRUD, key storage) lands in Phase 3; the probe
//! logic lives in `crate::providers::probe` so it is unit/integration testable.

use crate::core::AppResult;
use crate::providers::probe::{probe_endpoint, ProviderTestResult};

/// Probe a provider's OpenAI-compatible `/models` endpoint and report the result.
#[tauri::command]
pub async fn test_provider_connection(
    base_url: String,
    api_key: Option<String>,
) -> AppResult<ProviderTestResult> {
    probe_endpoint(&base_url, api_key).await
}