//! Provider connectivity probe.
//!
//! Shared by the `test_provider_connection` command and exercised by
//! integration tests against a local mock server. Kept free of Tauri types so
//! it can be reused by the Phase 3 provider abstraction.

use std::time::{Duration, Instant};

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::{Deserialize, Serialize};

use crate::core::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderTestResult {
    pub ok: bool,
    /// The URL that produced a usable response (or the last one tried).
    pub endpoint: String,
    pub status: Option<u16>,
    pub latency_ms: u64,
    pub model_count: Option<usize>,
    pub error: Option<String>,
}

/// Normalize a base URL and produce candidate `/models` endpoints to probe.
pub fn candidate_endpoints(base: &str) -> Vec<String> {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if trimmed.ends_with("/v1") {
        out.push(format!("{trimmed}/models"));
    } else {
        out.push(format!("{trimmed}/v1/models"));
        out.push(format!("{trimmed}/models"));
    }
    out.dedup();
    out
}

fn build_client(api_key: Option<&str>) -> reqwest::Client {
    let mut headers = HeaderMap::new();
    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            if let Ok(value) = HeaderValue::from_str(&format!("Bearer {}", key.trim())) {
                headers.insert(AUTHORIZATION, value);
            }
        }
    }
    reqwest::Client::builder()
        .default_headers(headers)
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_default()
}

/// Probe a provider's OpenAI-compatible `/models` endpoint.
///
/// Returns `ok: false` (not an error) when reachable but non-success so the UI
/// can display details. Only invalid input yields an `Err`.
pub async fn probe_endpoint(
    base_url: &str,
    api_key: Option<String>,
) -> AppResult<ProviderTestResult> {
    if base_url.trim().is_empty() {
        return Err(AppError::invalid("base URL is required"));
    }
    let base = base_url.trim();
    if !(base.starts_with("http://") || base.starts_with("https://")) {
        return Err(AppError::invalid(
            "base URL must start with http:// or https://",
        ));
    }

    let endpoints = candidate_endpoints(base);
    if endpoints.is_empty() {
        return Err(AppError::invalid("no valid endpoint to test"));
    }

    let client = build_client(api_key.as_deref());
    let mut last_endpoint = endpoints[0].clone();
    let mut last_error: Option<String> = None;
    let mut last_status: Option<u16> = None;
    let mut last_latency = 0u64;

    for endpoint in &endpoints {
        last_endpoint = endpoint.clone();
        let started = Instant::now();
        match client.get(endpoint).send().await {
            Ok(resp) => {
                let latency_ms = started.elapsed().as_millis() as u64;
                last_latency = latency_ms;
                let status = resp.status();
                let status_code = status.as_u16();

                if status.is_success() {
                    let body = resp.text().await.unwrap_or_default();
                    let model_count = serde_json::from_str::<serde_json::Value>(&body)
                        .ok()
                        .and_then(|v| {
                            v.get("data")
                                .and_then(|d| d.as_array())
                                .map(|a| a.len())
                                .or_else(|| v.as_array().map(|a| a.len()))
                        });
                    return Ok(ProviderTestResult {
                        ok: true,
                        endpoint: endpoint.clone(),
                        status: Some(status_code),
                        latency_ms,
                        model_count,
                        error: None,
                    });
                }

                // Reachable but rejected. Try the next candidate on 404/405;
                // otherwise report the response.
                last_status = Some(status_code);
                let body = resp.text().await.unwrap_or_default();
                let snippet = body.chars().take(200).collect::<String>();
                last_error = Some(format!("HTTP {status_code}: {snippet}"));

                if status_code != 404 && status_code != 405 {
                    return Ok(ProviderTestResult {
                        ok: false,
                        endpoint: endpoint.clone(),
                        status: Some(status_code),
                        latency_ms,
                        model_count: None,
                        error: last_error,
                    });
                }
            }
            Err(e) => {
                last_latency = started.elapsed().as_millis() as u64;
                last_status = None;
                last_error = Some(if e.is_timeout() {
                    "connection timed out".to_string()
                } else if e.is_connect() {
                    format!("could not connect: {e}")
                } else {
                    e.to_string()
                });
            }
        }
    }

    Ok(ProviderTestResult {
        ok: false,
        endpoint: last_endpoint,
        status: last_status,
        latency_ms: last_latency,
        model_count: None,
        error: last_error.or_else(|| Some("no reachable endpoint".to_string())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_with_v1_use_models_directly() {
        let c = candidate_endpoints("http://127.0.0.1:8080/v1");
        assert_eq!(c, vec!["http://127.0.0.1:8080/v1/models"]);
    }

    #[test]
    fn candidates_without_v1_try_both() {
        let c = candidate_endpoints("https://api.openai.com");
        assert_eq!(c[0], "https://api.openai.com/v1/models");
        assert!(c.contains(&"https://api.openai.com/models".to_string()));
    }

    #[test]
    fn candidates_trim_trailing_slash() {
        let c = candidate_endpoints("http://localhost:11434/v1/");
        assert_eq!(c, vec!["http://localhost:11434/v1/models"]);
    }

    #[test]
    fn empty_base_has_no_candidates() {
        assert!(candidate_endpoints("   ").is_empty());
    }
}