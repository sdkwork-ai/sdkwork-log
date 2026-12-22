//! Diagnostic context-pack content hashing and validation.
//!
//! A content hash covers every top-level pack member except `contentHash` and
//! `generatedAt`, serialized with canonical JSON and prefixed with `sha256:`.

use serde_json::{Map, Value};

use crate::canonical::{canonical_json, sha256_hex};
use crate::error::LogsError;

const REQUIRED_FIELDS: [&str; 12] = [
    "schemaVersion",
    "generatedAt",
    "profile",
    "budget",
    "traceId",
    "incident",
    "serviceContext",
    "correlation",
    "evidence",
    "redaction",
    "provenance",
    "contentHash",
];

const PROFILES: [&str; 4] = ["compact", "standard", "deep", "custom"];

/// Return a new pack with its `contentHash` computed and set.
///
/// The returned object equals the input plus `contentHash`; an existing value
/// is replaced. The hash is `sha256:` followed by the SHA-256 of the canonical
/// JSON of the pack without `contentHash` and `generatedAt`.
///
/// # Errors
///
/// Returns [`LogsError::InvalidContextPack`] when `pack` is not a JSON object.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::{finalize_context_pack, verify_content_hash};
///
/// let pack = json!({
///     "schemaVersion": "sdkwork.log-context.v1",
///     "generatedAt": "2026-12-22T06:48:02.120Z"
/// });
/// let finalized = finalize_context_pack(&pack).expect("pack is an object");
/// assert!(finalized["contentHash"].as_str().is_some_and(|hash| hash.starts_with("sha256:")));
/// assert!(verify_content_hash(&finalized));
/// assert!(finalize_context_pack(&json!([])).is_err());
/// ```
#[must_use = "the finalized context pack must be inspected"]
pub fn finalize_context_pack(pack: &Value) -> Result<Value, LogsError> {
    let Some(object) = pack.as_object() else {
        return Err(LogsError::InvalidContextPack);
    };
    let mut finalized = object.clone();
    let content_hash = compute_hash(object);
    finalized.insert("contentHash".to_owned(), Value::String(content_hash));
    Ok(Value::Object(finalized))
}

/// Verify that a pack's `contentHash` matches its canonical content.
///
/// Returns `true` only when `pack` is an object, `contentHash` is a string,
/// and that string equals the expected `sha256:` hash for the pack with
/// `contentHash` and `generatedAt` removed.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::{finalize_context_pack, verify_content_hash};
///
/// let finalized = finalize_context_pack(&json!({"traceId": "trace-1"})).expect("pack is an object");
/// assert!(verify_content_hash(&finalized));
/// assert!(!verify_content_hash(&json!({"contentHash": "sha256:0000"})));
/// ```
#[must_use]
pub fn verify_content_hash(pack: &Value) -> bool {
    let Some(object) = pack.as_object() else {
        return false;
    };
    let Some(expected) = object.get("contentHash").and_then(Value::as_str) else {
        return false;
    };
    expected == compute_hash(object)
}

/// Return ordered context-pack violation codes; an empty list means valid.
///
/// Required top-level fields must be present and non-null. Violation order is:
/// missing required fields, invalid `schemaVersion`, invalid `profile`,
/// invalid `redaction.applied`, invalid `provenance.contentTrust`, invalid
/// `budget`, then invalid `contentHash`.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::{
///     finalize_context_pack, validate_context_pack,
/// };
///
/// let pack = json!({
///     "schemaVersion": "sdkwork.log-context.v1",
///     "generatedAt": "2026-12-22T06:48:02.120Z",
///     "profile": "compact",
///     "budget": {"maxTokens": 10, "estimatedTokens": 5},
///     "traceId": "trace-1",
///     "incident": {},
///     "serviceContext": {},
///     "correlation": {},
///     "evidence": {},
///     "redaction": {"applied": true},
///     "provenance": {"contentTrust": "untrusted-data"}
/// });
/// let finalized = finalize_context_pack(&pack).expect("pack is an object");
/// assert!(validate_context_pack(&finalized).is_empty());
/// assert_eq!(
///     validate_context_pack(&json!({})).first().map(String::as_str),
///     Some("missing:schemaVersion")
/// );
/// ```
#[must_use]
pub fn validate_context_pack(pack: &Value) -> Vec<String> {
    let empty = Map::new();
    let value = pack.as_object().unwrap_or(&empty);
    let mut violations = Vec::new();

    for field in REQUIRED_FIELDS {
        match value.get(field) {
            None | Some(Value::Null) => violations.push(format!("missing:{field}")),
            Some(_) => {}
        }
    }

    if let Some(schema_version) = value.get("schemaVersion") {
        if !schema_version.is_null() && schema_version.as_str() != Some("sdkwork.log-context.v1") {
            violations.push("invalid:schemaVersion".to_owned());
        }
    }

    if let Some(profile) = value.get("profile") {
        if !profile.is_null()
            && !profile
                .as_str()
                .is_some_and(|profile| PROFILES.contains(&profile))
        {
            violations.push("invalid:profile".to_owned());
        }
    }

    if let Some(redaction) = value.get("redaction") {
        if !redaction.is_null()
            && !redaction
                .as_object()
                .is_some_and(|object| object.get("applied") == Some(&Value::Bool(true)))
        {
            violations.push("invalid:redaction.applied".to_owned());
        }
    }

    if let Some(provenance) = value.get("provenance") {
        if !provenance.is_null()
            && !provenance.as_object().is_some_and(|object| {
                object.get("contentTrust").and_then(Value::as_str) == Some("untrusted-data")
            })
        {
            violations.push("invalid:provenance.contentTrust".to_owned());
        }
    }

    if let Some(budget) = value.get("budget") {
        if !budget.is_null() && !valid_budget(budget) {
            violations.push("invalid:budget".to_owned());
        }
    }

    if let Some(content_hash) = value.get("contentHash") {
        if !content_hash.is_null() && !verify_content_hash(pack) {
            violations.push("invalid:contentHash".to_owned());
        }
    }

    violations
}

fn valid_budget(budget: &Value) -> bool {
    let Some(object) = budget.as_object() else {
        return false;
    };
    let Some(max_tokens) = object.get("maxTokens").and_then(Value::as_f64) else {
        return false;
    };
    let Some(estimated_tokens) = object.get("estimatedTokens").and_then(Value::as_f64) else {
        return false;
    };
    estimated_tokens <= max_tokens
}

fn compute_hash(pack: &Map<String, Value>) -> String {
    let mut filtered = Map::new();
    for (key, value) in pack {
        if key != "contentHash" && key != "generatedAt" {
            filtered.insert(key.clone(), value.clone());
        }
    }
    format!(
        "sha256:{}",
        sha256_hex(&canonical_json(&Value::Object(filtered)))
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finalize_requires_an_object() {
        assert_eq!(
            finalize_context_pack(&json!([])),
            Err(LogsError::InvalidContextPack)
        );
    }

    #[test]
    fn generated_at_does_not_change_the_content_hash() {
        let pack = json!({"traceId": "trace-1", "generatedAt": "2026-12-22T06:48:02.120Z"});
        let finalized = finalize_context_pack(&pack).expect("pack is an object");
        let mut regenerated = finalized.clone();
        regenerated["generatedAt"] = json!("2026-12-23T00:00:00.000Z");
        assert!(verify_content_hash(&regenerated));
        regenerated["traceId"] = json!("trace-2");
        assert!(!verify_content_hash(&regenerated));
    }

    #[test]
    fn budget_requires_numeric_bounds_and_fits() {
        let mut pack = json!({
            "schemaVersion": "sdkwork.log-context.v1",
            "generatedAt": "2026-12-22T06:48:02.120Z",
            "profile": "compact",
            "budget": {"maxTokens": 10, "estimatedTokens": 5},
            "traceId": "trace-1",
            "incident": {},
            "serviceContext": {},
            "correlation": {},
            "evidence": {},
            "redaction": {"applied": true},
            "provenance": {"contentTrust": "untrusted-data"}
        });
        let finalized = finalize_context_pack(&pack).expect("pack is an object");
        assert!(validate_context_pack(&finalized).is_empty());

        pack["budget"] = json!({"maxTokens": 10, "estimatedTokens": "5"});
        let finalized = finalize_context_pack(&pack).expect("pack is an object");
        assert_eq!(validate_context_pack(&finalized), vec!["invalid:budget"]);
    }
}
