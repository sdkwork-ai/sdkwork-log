//! RFC 8785-oriented canonical JSON and SHA-256 helpers.
//!
//! Object keys are ordered by UTF-16 code units, strings preserve non-ASCII
//! characters, and numbers use ECMAScript `Number::toString` formatting so
//! the output matches the canonical JSON used by the other SDKWork language
//! packages.

use std::cmp::Ordering;

use serde_json::{Number, Value};
use sha2::{Digest, Sha256};

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Serialize a JSON-compatible value as compact canonical JSON.
///
/// Object keys are sorted lexicographically by UTF-16 code units. No
/// insignificant whitespace is emitted. Strings escape only JSON-required
/// characters; slash, HTML characters, and non-ASCII characters are preserved.
/// Numbers follow ECMAScript formatting, with `-0` serialized as `0`.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use sdkwork_log_rust::canonical_json;
///
/// let value = json!({"b": 1, "a": [true, null, "café <>&/\n"]});
/// assert_eq!(
///     canonical_json(&value),
///     "{\"a\":[true,null,\"café <>&/\\n\"],\"b\":1}"
/// );
/// ```
#[must_use]
pub fn canonical_json(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, &mut output);
    output
}

/// Return the lowercase hexadecimal SHA-256 digest of the UTF-8 encoding of `text`.
///
/// # Examples
///
/// ```
/// use sdkwork_log_rust::sha256_hex;
///
/// assert_eq!(
///     sha256_hex("hello"),
///     "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
/// );
/// ```
#[must_use]
pub fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        output.push(HEX_DIGITS[usize::from(byte >> 4)] as char);
        output.push(HEX_DIGITS[usize::from(byte & 0x0f)] as char);
    }
    output
}

fn write_value(value: &Value, output: &mut String) {
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(true) => output.push_str("true"),
        Value::Bool(false) => output.push_str("false"),
        Value::Number(number) => write_number(number, output),
        Value::String(text) => write_string(text, output),
        Value::Array(items) => {
            output.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_value(item, output);
            }
            output.push(']');
        }
        Value::Object(object) => {
            let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
            keys.sort_by(|left, right| compare_utf16(left, right));
            output.push('{');
            for (index, key) in keys.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_string(key, output);
                output.push(':');
                if let Some(item) = object.get(*key) {
                    write_value(item, output);
                }
            }
            output.push('}');
        }
    }
}

fn compare_utf16(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        write_escaped_character(character, output);
    }
    output.push('"');
}

fn write_escaped_character(character: char, output: &mut String) {
    match character {
        '"' => output.push_str("\\\""),
        '\\' => output.push_str("\\\\"),
        '\u{0008}' => output.push_str("\\b"),
        '\u{000c}' => output.push_str("\\f"),
        '\n' => output.push_str("\\n"),
        '\r' => output.push_str("\\r"),
        '\t' => output.push_str("\\t"),
        control if (control as u32) < 0x20 => {
            let code = control as u32;
            output.push_str("\\u00");
            output.push(HEX_DIGITS[usize::try_from((code >> 4) & 0x0f).unwrap_or(0)] as char);
            output.push(HEX_DIGITS[usize::try_from(code & 0x0f).unwrap_or(0)] as char);
        }
        other => output.push(other),
    }
}

fn write_number(number: &Number, output: &mut String) {
    if let Some(value) = number.as_f64() {
        if value.is_finite() {
            if value == 0.0 {
                output.push('0');
            } else {
                let mut buffer = ryu_js::Buffer::new();
                output.push_str(buffer.format_finite(value));
            }
            return;
        }
    }
    output.push_str(&number.to_string());
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn object_keys_are_sorted_by_utf16_code_units() {
        let value = json!({"😀": 2, "\u{ff00}": 1});
        assert_eq!(canonical_json(&value), "{\"😀\":2,\"\u{ff00}\":1}");
    }

    #[test]
    fn strings_escape_only_json_required_characters() {
        let value = json!({"text": "a\n\t\u{0001}/<>&é"});
        assert_eq!(canonical_json(&value), "{\"text\":\"a\\n\\t\\u0001/<>&é\"}");
    }

    #[test]
    fn numbers_use_ecmascript_formatting() {
        assert_eq!(canonical_json(&json!(1.0)), "1");
        assert_eq!(canonical_json(&json!(-0.0)), "0");
        assert_eq!(canonical_json(&json!(1e-7)), "1e-7");
        assert_eq!(canonical_json(&json!(1e-6)), "0.000001");
        assert_eq!(canonical_json(&json!(1e20)), "100000000000000000000");
        assert_eq!(canonical_json(&json!(1e21)), "1e+21");
        assert_eq!(canonical_json(&json!(1.5)), "1.5");
        assert_eq!(canonical_json(&json!(u64::MAX)), "18446744073709552000");
    }

    #[test]
    fn sha256_hex_matches_known_digests() {
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex("hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }
}
