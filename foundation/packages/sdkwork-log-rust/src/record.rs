//! Validation and canonical JSONL serialization for `sdkwork.log.v1` records.

use serde_json::{Map, Value};

use crate::canonical::canonical_json;

const LEVELS: [&str; 5] = ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"];

const REQUIRED_FIELDS: [&str; 8] = [
    "timestamp",
    "level",
    "message",
    "service",
    "serviceVersion",
    "environment",
    "instance",
    "logger",
];

/// Return ordered canonical-record violation codes; an empty list means valid.
///
/// A non-object record is treated as an empty object. Required fields must be
/// non-empty strings. An `ERROR` record additionally requires `event` and
/// `traceId`, plus an `error` object with non-empty `code`, `type`, and
/// `message` and either a non-empty `stack` or `stackState: "unavailable"`
/// with a non-empty `stackReason`. `fatal: true` requires `escaped: true`.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::validate_record;
///
/// let valid = json!({
///     "timestamp": "2026-12-22T06:47:24.984Z",
///     "level": "INFO",
///     "message": "hello",
///     "service": "service",
///     "serviceVersion": "0.1.0",
///     "environment": "production",
///     "instance": "instance-1",
///     "logger": "service::main"
/// });
/// assert!(validate_record(&valid).is_empty());
/// assert_eq!(
///     validate_record(&json!({"level": "INFO", "message": "hello"})).first().map(String::as_str),
///     Some("missing:timestamp")
/// );
/// ```
#[must_use]
pub fn validate_record(record: &Value) -> Vec<String> {
    let empty = Map::new();
    let value = record.as_object().unwrap_or(&empty);
    let mut violations = Vec::new();

    for field in REQUIRED_FIELDS {
        if !non_empty_string(value.get(field)) {
            violations.push(format!("missing:{field}"));
        }
    }

    let level = value
        .get("level")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    if let Some(level) = level {
        if !LEVELS.contains(&level) {
            violations.push("invalid:level".to_owned());
        }
    }

    if let Some(schema_version) = value.get("schemaVersion") {
        if !schema_version.is_null() && schema_version.as_str() != Some("sdkwork.log.v1") {
            violations.push("invalid:schemaVersion".to_owned());
        }
    }

    if matches!(level, Some("WARN" | "ERROR")) && !non_empty_string(value.get("event")) {
        violations.push("missing:event".to_owned());
    }

    if level == Some("ERROR") {
        if !non_empty_string(value.get("traceId")) {
            violations.push("missing:traceId".to_owned());
        }
        match value.get("error").and_then(Value::as_object) {
            None => violations.push("missing:error".to_owned()),
            Some(error) => {
                for field in ["code", "type", "message"] {
                    if !non_empty_string(error.get(field)) {
                        violations.push(format!("missing:error.{field}"));
                    }
                }
                let stack_valid = non_empty_string(error.get("stack"))
                    || (error.get("stackState").and_then(Value::as_str) == Some("unavailable")
                        && non_empty_string(error.get("stackReason")));
                if !stack_valid {
                    violations.push("missing:error.stack".to_owned());
                }
                if error.get("fatal") == Some(&Value::Bool(true))
                    && error.get("escaped") != Some(&Value::Bool(true))
                {
                    violations.push("invalid:error.fatal".to_owned());
                }
            }
        }
    }

    violations
}

/// Serialize a record as one canonical JSON line terminated by LF.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::serialize_record;
///
/// assert_eq!(serialize_record(&json!({"b": 1, "a": 2})), "{\"a\":2,\"b\":1}\n");
/// ```
#[must_use]
pub fn serialize_record(record: &Value) -> String {
    let mut output = canonical_json(record);
    output.push('\n');
    output
}

fn non_empty_string(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn violations_follow_contract_order() {
        let record = json!({
            "level": "ERROR",
            "schemaVersion": "sdkwork.log.v2"
        });
        assert_eq!(
            validate_record(&record),
            vec![
                "missing:timestamp",
                "missing:message",
                "missing:service",
                "missing:serviceVersion",
                "missing:environment",
                "missing:instance",
                "missing:logger",
                "invalid:schemaVersion",
                "missing:event",
                "missing:traceId",
                "missing:error",
            ]
        );
    }

    #[test]
    fn unavailable_stack_requires_a_reason() {
        let base = json!({
            "timestamp": "2026-12-22T06:47:24.984Z",
            "level": "ERROR",
            "message": "failed",
            "service": "service",
            "serviceVersion": "0.1.0",
            "environment": "production",
            "instance": "instance-1",
            "logger": "service::main",
            "event": "operation.failed",
            "traceId": "trace-1",
            "error": {
                "code": "50001",
                "type": "RepositoryError",
                "message": "failed",
                "stackState": "unavailable",
                "stackReason": "stack capture disabled"
            }
        });
        assert!(validate_record(&base).is_empty());

        let mut without_reason = base;
        if let Some(error) = without_reason["error"].as_object_mut() {
            error.remove("stackReason");
        }
        assert_eq!(
            validate_record(&without_reason),
            vec!["missing:error.stack"]
        );
    }

    #[test]
    fn fatal_error_requires_escaped_true() {
        let record = json!({
            "timestamp": "2026-12-22T06:47:24.984Z",
            "level": "ERROR",
            "message": "failed",
            "service": "service",
            "serviceVersion": "0.1.0",
            "environment": "production",
            "instance": "instance-1",
            "logger": "service::main",
            "event": "operation.failed",
            "traceId": "trace-1",
            "error": {
                "code": "50001",
                "type": "RepositoryError",
                "message": "failed",
                "stack": "RepositoryError: failed",
                "fatal": true
            }
        });
        assert_eq!(validate_record(&record), vec!["invalid:error.fatal"]);
    }
}
