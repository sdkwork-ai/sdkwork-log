//! Secret-key detection and text/attribute redaction.
//!
//! Redaction follows the `sdkwork-log` contract: bearer tokens and
//! secret-like assignments are masked in text, and object entries with
//! sensitive keys are replaced regardless of their value type.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

/// The marker substituted for redacted content.
pub const REDACTED: &str = "[REDACTED]";

/// Lowercase substrings that identify a sensitive object key.
const SENSITIVE_MARKERS: [&str; 15] = [
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "cookie",
    "private_key",
    "access_key",
    "credential",
    "verification_code",
    "verificationcode",
    "otp",
];

const BEARER_PATTERN: &str = r"(?i)(?-u:\b)Bearer\s+[A-Za-z0-9._~+/=-]+";
const ASSIGNMENT_PATTERN: &str = concat!(
    r"(?i)(?-u:\b)(password|passwd|secret|token|api[_-]?key|cookie|",
    r"verification[_-]?code|otp)(?-u:\b)(\s*[:=]\s*)([^\s,;]+)"
);

fn bearer_pattern() -> Option<&'static Regex> {
    static PATTERN: OnceLock<Option<Regex>> = OnceLock::new();
    PATTERN
        .get_or_init(|| Regex::new(BEARER_PATTERN).ok())
        .as_ref()
}

fn assignment_pattern() -> Option<&'static Regex> {
    static PATTERN: OnceLock<Option<Regex>> = OnceLock::new();
    PATTERN
        .get_or_init(|| Regex::new(ASSIGNMENT_PATTERN).ok())
        .as_ref()
}

/// Return `true` when `key` contains a sensitive marker.
///
/// Matching is case-insensitive and substring-based, so names such as
/// `accessToken`, `x-api-key`, and `verification_code` are sensitive.
///
/// # Examples
///
/// ```
/// use sdkwork_log_rust::is_sensitive_key;
///
/// assert!(is_sensitive_key("Authorization"));
/// assert!(is_sensitive_key("verification_code"));
/// assert!(!is_sensitive_key("requestId"));
/// ```
#[must_use]
pub fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    SENSITIVE_MARKERS
        .iter()
        .any(|marker| lower.contains(marker))
}

/// Mask bearer tokens and secret-like assignments in `text`.
///
/// Bearer tokens are replaced with `Bearer [REDACTED]` first. Assignments keep
/// their original name and separator and replace only the value with
/// `[REDACTED]`. Text without a matching pattern is returned unchanged.
///
/// # Examples
///
/// ```
/// use sdkwork_log_rust::redact_text;
///
/// assert_eq!(
///     redact_text("Authorization: Bearer canary.token"),
///     "Authorization: Bearer [REDACTED]"
/// );
/// assert_eq!(redact_text("password=hunter2, next=ok"), "password=[REDACTED], next=ok");
/// assert_eq!(redact_text("no secrets here"), "no secrets here");
/// ```
#[must_use]
pub fn redact_text(text: &str) -> String {
    let with_bearer = match bearer_pattern() {
        Some(pattern) => pattern.replace_all(text, "Bearer [REDACTED]").into_owned(),
        None => text.to_owned(),
    };
    match assignment_pattern() {
        Some(pattern) => pattern
            .replace_all(&with_bearer, |captures: &regex::Captures<'_>| {
                let name = captures.get(1).map_or("", |matched| matched.as_str());
                let separator = captures.get(2).map_or("", |matched| matched.as_str());
                format!("{name}{separator}{REDACTED}")
            })
            .into_owned(),
        None => with_bearer,
    }
}

/// Recursively redact sensitive object keys and string values.
///
/// Arrays preserve element order and object entries whose key is sensitive
/// become `[REDACTED]` regardless of their value. Null, booleans, and numbers
/// are copied unchanged.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::sanitize_attributes;
///
/// let attributes = json!({
///     "user": "alice",
///     "password": "hunter2",
///     "nested": ["Bearer canary.token"]
/// });
/// let sanitized = sanitize_attributes(&attributes);
/// assert_eq!(sanitized["user"], "alice");
/// assert_eq!(sanitized["password"], "[REDACTED]");
/// assert_eq!(sanitized["nested"][0], "Bearer [REDACTED]");
/// ```
#[must_use]
pub fn sanitize_attributes(attributes: &Value) -> Value {
    match attributes {
        Value::String(text) => Value::String(redact_text(text)),
        Value::Array(items) => Value::Array(items.iter().map(sanitize_attributes).collect()),
        Value::Object(object) => {
            let mut sanitized = Map::new();
            for (key, value) in object {
                let item = if is_sensitive_key(key) {
                    Value::String(REDACTED.to_owned())
                } else {
                    sanitize_attributes(value)
                };
                sanitized.insert(key.clone(), item);
            }
            Value::Object(sanitized)
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn sensitive_key_matching_is_case_insensitive() {
        assert!(is_sensitive_key("X-API-KEY"));
        assert!(is_sensitive_key("accessToken"));
        assert!(is_sensitive_key("verification_code"));
        assert!(is_sensitive_key("verificationcode"));
        assert!(!is_sensitive_key("requestId"));
    }

    #[test]
    fn bearer_tokens_are_replaced_before_assignments() {
        assert_eq!(
            redact_text("TOKEN: Bearer canary.value"),
            "TOKEN: [REDACTED] [REDACTED]"
        );
        assert_eq!(redact_text("Bearer abc.def-123"), "Bearer [REDACTED]");
        assert_eq!(redact_text("no secrets here"), "no secrets here");
    }

    #[test]
    fn sanitize_preserves_scalars_and_redacts_nested_values() {
        let input = json!({
            "user": "alice",
            "password": {"nested": "hunter2"},
            "nested": ["Bearer canary.value", 7, null, true]
        });
        let output = sanitize_attributes(&input);
        assert_eq!(output["user"], "alice");
        assert_eq!(output["password"], "[REDACTED]");
        assert_eq!(output["nested"][0], "Bearer [REDACTED]");
        assert_eq!(output["nested"][1], 7);
        assert!(output["nested"][2].is_null());
        assert_eq!(output["nested"][3], true);
    }
}
