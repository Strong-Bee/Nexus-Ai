//! Secure secret storage using the operating system credential store
//! (Windows Credential Manager via the `keyring` crate).

use crate::core::{AppError, AppResult};

const SERVICE: &str = "com.nexusai.desktop";

fn entry(key: &str) -> AppResult<keyring::Entry> {
    keyring::Entry::new(SERVICE, key)
        .map_err(|e| AppError::Internal(format!("credential store error: {e}")))
}

/// Store a secret under `key`.
pub fn set_secret(key: &str, value: &str) -> AppResult<()> {
    entry(key)?
        .set_password(value)
        .map_err(|e| AppError::Internal(format!("failed to store secret: {e}")))
}

/// Retrieve a secret, returning `None` when it does not exist.
pub fn get_secret(key: &str) -> AppResult<Option<String>> {
    match entry(key)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(AppError::Internal(format!("failed to read secret: {e}"))),
    }
}

/// Delete a secret (no error if absent).
pub fn delete_secret(key: &str) -> AppResult<()> {
    match entry(key)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(AppError::Internal(format!("failed to delete secret: {e}"))),
    }
}

/// Whether a secret exists for `key`.
pub fn has_secret(key: &str) -> bool {
    matches!(get_secret(key), Ok(Some(_)))
}

/// Keyring key for a provider's API key.
pub fn provider_key(provider_id: &str) -> String {
    format!("provider:{provider_id}")
}