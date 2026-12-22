//! Canonical structured errors and deterministic fingerprints.
//!
//! Error parts are accepted as JSON-like `serde_json::Value` objects so
//! callers can forward decoded error payloads without an intermediate type.

use std::fmt;

use serde_json::{Map, Value};

use crate::canonical::{canonical_json, sha256_hex};

/// Error returned by fallible `sdkwork-log` operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogsError {
    /// A context pack that must be a JSON object was not one.
    InvalidContextPack,
}

impl fmt::Display for LogsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidContextPack => formatter.write_str("context pack must be a JSON object"),
        }
    }
}

impl std::error::Error for LogsError {}

/// Compute the `v1:` deterministic fingerprint of a structured error.
///
/// The hash input is the canonical JSON array `[code, type, operation_id,
/// first_frame]`. A missing operation id or first frame becomes `null`; a
/// present first frame contributes `[function, file, line]`, with missing
/// fields treated as `null`.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::fingerprint;
///
/// let frame = json!({"function": "load_overview", "file": "postgres.rs", "line": 123});
/// let value = fingerprint(
///     "50001",
///     "RepositoryError",
///     Some("datacenter.overview.retrieve"),
///     Some(&frame),
/// );
/// assert_eq!(
///     value,
///     "v1:17d62122d9cd75946ad7485eb5a01e02d790d0dade736c3bae5872135ea4c91f"
/// );
/// ```
#[must_use]
pub fn fingerprint(
    code: &str,
    error_type: &str,
    operation_id: Option<&str>,
    first_frame: Option<&Value>,
) -> String {
    let frame = match first_frame {
        Some(frame) if !frame.is_null() => Value::Array(vec![
            frame_field(frame, "function"),
            frame_field(frame, "file"),
            frame_field(frame, "line"),
        ]),
        _ => Value::Null,
    };
    let tuple = Value::Array(vec![
        Value::String(code.to_owned()),
        Value::String(error_type.to_owned()),
        operation_id.map_or(Value::Null, |value| Value::String(value.to_owned())),
        frame,
    ]);
    format!("v1:{}", sha256_hex(&canonical_json(&tuple)))
}

fn frame_field(frame: &Value, field: &str) -> Value {
    frame.get(field).cloned().unwrap_or(Value::Null)
}

/// Build a canonical error object from a JSON-like parts object.
///
/// Returns `None` unless `parts` is an object with non-empty string `code`,
/// `type`, and `message`. The result carries those three fields plus every
/// present optional field (`stack`, `frames`, `causes`, `retryable`,
/// `escaped`, `fatal`) and the computed `fingerprint`. Unknown fields are
/// ignored. A true `fatal` always forces `escaped` to true. The fingerprint
/// uses the first frame marked `inApp: true`, otherwise the first frame, or
/// no frame when `frames` is absent or not an array.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::build_error;
///
/// let parts = json!({
///     "code": "50001",
///     "type": "RepositoryError",
///     "message": "minimal"
/// });
/// let error = build_error(&parts, None).expect("required parts are present");
/// assert!(error["fingerprint"].as_str().is_some_and(|value| value.starts_with("v1:")));
/// assert!(build_error(&json!({"code": "50001"}), None).is_none());
/// ```
#[must_use]
pub fn build_error(parts: &Value, operation_id: Option<&str>) -> Option<Value> {
    let parts = parts.as_object()?;
    let code = non_empty_string(parts, "code")?;
    let error_type = non_empty_string(parts, "type")?;
    let message = non_empty_string(parts, "message")?;

    let mut result = Map::new();
    result.insert("code".to_owned(), Value::String(code.to_owned()));
    result.insert("type".to_owned(), Value::String(error_type.to_owned()));
    result.insert("message".to_owned(), Value::String(message.to_owned()));
    for field in ["stack", "frames", "causes", "retryable", "escaped", "fatal"] {
        if let Some(value) = parts.get(field) {
            result.insert(field.to_owned(), value.clone());
        }
    }
    if result.get("fatal") == Some(&Value::Bool(true)) {
        result.insert("escaped".to_owned(), Value::Bool(true));
    }

    let frames = parts.get("frames").and_then(Value::as_array);
    let candidate = frames.and_then(|frames| {
        frames
            .iter()
            .find(|frame| {
                frame
                    .as_object()
                    .is_some_and(|object| object.get("inApp") == Some(&Value::Bool(true)))
            })
            .or_else(|| frames.first())
    });
    let first_frame = match candidate {
        Some(frame) if frame.is_object() => Some(frame),
        _ => None,
    };

    result.insert(
        "fingerprint".to_owned(),
        Value::String(fingerprint(code, error_type, operation_id, first_frame)),
    );
    Some(Value::Object(result))
}

fn non_empty_string<'a>(object: &'a Map<String, Value>, field: &str) -> Option<&'a str> {
    object
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn build_error_requires_non_empty_core_fields() {
        assert!(build_error(&json!({}), None).is_none());
        assert!(build_error(
            &json!({"code": "50001", "type": "RepositoryError", "message": ""}),
            None
        )
        .is_none());
        assert!(build_error(
            &json!({"code": "50001", "type": "RepositoryError", "message": "minimal"}),
            None
        )
        .is_some());
    }

    #[test]
    fn fatal_forces_escaped_to_true() {
        let parts = json!({
            "code": "50001",
            "type": "RepositoryError",
            "message": "fatal",
            "fatal": true,
            "escaped": false,
            "unknown": "ignored"
        });
        let error = build_error(&parts, None).expect("valid parts");
        assert_eq!(error["fatal"], true);
        assert_eq!(error["escaped"], true);
        assert!(error.get("unknown").is_none());
    }

    #[test]
    fn in_app_frame_is_preferred_for_fingerprint() {
        let parts = json!({
            "code": "50001",
            "type": "RepositoryError",
            "message": "failed",
            "frames": [
                {"function": "framework_frame", "inApp": false},
                {"function": "load_overview", "file": "postgres.rs", "line": 123, "inApp": true}
            ]
        });
        let error = build_error(&parts, None).expect("valid parts");
        let expected = fingerprint("50001", "RepositoryError", None, Some(&parts["frames"][1]));
        assert_eq!(error["fingerprint"], expected);
    }

    #[test]
    fn missing_frame_fields_become_null() {
        let parts = json!({"code": "50001", "type": "RepositoryError", "message": "failed"});
        let error = build_error(&parts, None).expect("valid parts");
        let expected = fingerprint("50001", "RepositoryError", None, None);
        assert_eq!(error["fingerprint"], expected);
    }
}
