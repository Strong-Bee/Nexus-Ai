//! Unit tests for core modules.

use nexus_ai_lib::core::{AppError, AppResult};

#[test]
fn app_error_serializes_with_code_and_message() {
    let err = AppError::NotFound("conversation abc".to_string());
    let json = serde_json::to_value(&err).unwrap();
    assert_eq!(json["code"], "not_found");
    assert_eq!(json["message"], "not found: conversation abc");
}

#[test]
fn app_error_invalid_argument_serializes() {
    let err = AppError::invalid("bad input");
    let json = serde_json::to_value(&err).unwrap();
    assert_eq!(json["code"], "invalid_argument");
    assert_eq!(json["message"], "invalid argument: bad input");
}

#[test]
fn app_result_type_aliases_work() {
    fn returns_ok() -> AppResult<i32> {
        Ok(42)
    }
    fn returns_err() -> AppResult<i32> {
        Err(AppError::Internal("boom".into()))
    }
    assert_eq!(returns_ok().unwrap(), 42);
    assert!(returns_err().is_err());
}

#[test]
fn uuid_ids_are_unique() {
    let a = nexus_ai_lib::core::next_id();
    let b = nexus_ai_lib::core::next_id();
    assert_ne!(a, b);
    assert_eq!(a.len(), 36); // v4 uuid
}