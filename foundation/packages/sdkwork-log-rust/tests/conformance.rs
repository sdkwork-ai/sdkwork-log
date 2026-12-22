//! Shared-fixture conformance tests for every `sdkwork-log` operation.

use std::fs;
use std::path::PathBuf;

use sdkwork_log_rust::{
    build_error, canonical_json, finalize_context_pack, fingerprint, is_sensitive_key, redact_text,
    sanitize_attributes, serialize_record, sha256_hex, validate_context_pack, validate_record,
    verify_content_hash,
};
use serde_json::Value;

fn load_fixtures() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("specs")
        .join("conformance")
        .join("fixtures.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("failed to parse {}: {error}", path.display()))
}

fn string_argument<'a>(case: &'a Value, name: &str) -> &'a str {
    case.get("args")
        .and_then(|args| args.get(name))
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("fixture argument {name} must be a string"))
}

fn violations_value(violations: Vec<String>) -> Value {
    Value::Array(violations.into_iter().map(Value::String).collect())
}

#[test]
fn redaction_is_sensitive_key_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["redaction"]["is_sensitive_key"]
        .as_array()
        .expect("redaction.is_sensitive_key fixtures must be an array");
    for case in cases {
        let key = string_argument(case, "key");
        let expected = case["output"]
            .as_bool()
            .expect("is_sensitive_key output must be a boolean");
        assert_eq!(is_sensitive_key(key), expected, "key={key:?}");
    }
}

#[test]
fn redaction_redact_text_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["redaction"]["redact_text"]
        .as_array()
        .expect("redaction.redact_text fixtures must be an array");
    for case in cases {
        let expected = case["output"]
            .as_str()
            .expect("redact_text output must be a string");
        assert_eq!(redact_text(string_argument(case, "text")), expected);
    }
}

#[test]
fn redaction_sanitize_attributes_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["redaction"]["sanitize_attributes"]
        .as_array()
        .expect("redaction.sanitize_attributes fixtures must be an array");
    for case in cases {
        let actual = sanitize_attributes(&case["args"]["attributes"]);
        assert_eq!(actual, case["output"]);
    }
}

#[test]
fn canonical_canonical_json_matches_fixtures_exactly() {
    let fixtures = load_fixtures();
    let cases = fixtures["canonical"]["canonical_json"]
        .as_array()
        .expect("canonical.canonical_json fixtures must be an array");
    for case in cases {
        let expected = case["output"]
            .as_str()
            .expect("canonical_json output must be a string");
        assert_eq!(canonical_json(&case["args"]["value"]), expected);
    }
}

#[test]
fn canonical_sha256_hex_matches_fixtures_exactly() {
    let fixtures = load_fixtures();
    let cases = fixtures["canonical"]["sha256_hex"]
        .as_array()
        .expect("canonical.sha256_hex fixtures must be an array");
    for case in cases {
        let expected = case["output"]
            .as_str()
            .expect("sha256_hex output must be a string");
        assert_eq!(sha256_hex(string_argument(case, "text")), expected);
    }
}

#[test]
fn error_fingerprint_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["error"]["fingerprint"]
        .as_array()
        .expect("error.fingerprint fixtures must be an array");
    for case in cases {
        let operation_id = case["args"].get("operation_id").and_then(Value::as_str);
        let first_frame = case["args"]
            .get("first_frame")
            .filter(|frame| !frame.is_null());
        let expected = case["output"]
            .as_str()
            .expect("fingerprint output must be a string");
        assert_eq!(
            fingerprint(
                string_argument(case, "code"),
                string_argument(case, "type"),
                operation_id,
                first_frame,
            ),
            expected
        );
    }
}

#[test]
fn error_build_error_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["error"]["build_error"]
        .as_array()
        .expect("error.build_error fixtures must be an array");
    for case in cases {
        let operation_id = case["args"].get("operation_id").and_then(Value::as_str);
        let actual = build_error(&case["args"]["parts"], operation_id).unwrap_or(Value::Null);
        assert_eq!(actual, case["output"]);
    }
}

#[test]
fn record_validate_record_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["record"]["validate_record"]
        .as_array()
        .expect("record.validate_record fixtures must be an array");
    for case in cases {
        let actual = violations_value(validate_record(&case["args"]["record"]));
        assert_eq!(actual, case["output"]);
    }
}

#[test]
fn record_serialize_record_matches_fixtures_exactly() {
    let fixtures = load_fixtures();
    let cases = fixtures["record"]["serialize_record"]
        .as_array()
        .expect("record.serialize_record fixtures must be an array");
    for case in cases {
        let expected = case["output"]
            .as_str()
            .expect("serialize_record output must be a string");
        assert_eq!(serialize_record(&case["args"]["record"]), expected);
    }
}

#[test]
fn context_pack_finalize_context_pack_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["context_pack"]["finalize_context_pack"]
        .as_array()
        .expect("context_pack.finalize_context_pack fixtures must be an array");
    for case in cases {
        let actual = finalize_context_pack(&case["args"]["pack"])
            .expect("fixture pack must be a JSON object");
        assert_eq!(actual, case["output"]);
    }
}

#[test]
fn context_pack_verify_content_hash_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["context_pack"]["verify_content_hash"]
        .as_array()
        .expect("context_pack.verify_content_hash fixtures must be an array");
    for case in cases {
        let expected = case["output"]
            .as_bool()
            .expect("verify_content_hash output must be a boolean");
        assert_eq!(verify_content_hash(&case["args"]["pack"]), expected);
    }
}

#[test]
fn context_pack_validate_context_pack_matches_fixtures() {
    let fixtures = load_fixtures();
    let cases = fixtures["context_pack"]["validate_context_pack"]
        .as_array()
        .expect("context_pack.validate_context_pack fixtures must be an array");
    for case in cases {
        let actual = violations_value(validate_context_pack(&case["args"]["pack"]));
        assert_eq!(actual, case["output"]);
    }
}
