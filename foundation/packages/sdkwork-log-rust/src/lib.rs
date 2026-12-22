//! Cross-language SDKWork logging primitives for Rust.
//!
//! The crate implements the `sdkwork-log` contract (version `0.1.0`):
//! canonical JSONL records, structured error fingerprints, redaction, and
//! diagnostic context-pack hashing and validation. Every operation is
//! deterministic, side-effect free, and host neutral. The crate never installs
//! a logger, writes to stdout/stderr, or performs I/O.
//!
//! # Examples
//!
//! ```
//! use serde_json::json;
//! use sdkwork_log_rust::{
//!     canonical_json, finalize_context_pack, verify_content_hash,
//! };
//!
//! let value = json!({"b": 1, "a": [true, null]});
//! assert_eq!(canonical_json(&value), r#"{"a":[true,null],"b":1}"#);
//!
//! let pack = json!({
//!     "schemaVersion": "sdkwork.log-context.v1",
//!     "generatedAt": "2026-12-22T06:48:02.120Z"
//! });
//! let finalized = finalize_context_pack(&pack).expect("pack is an object");
//! assert!(verify_content_hash(&finalized));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod canonical;
pub mod context_pack;
pub mod error;
pub mod record;
pub mod redaction;

pub use canonical::{canonical_json, sha256_hex};
pub use context_pack::{finalize_context_pack, validate_context_pack, verify_content_hash};
pub use error::{build_error, fingerprint, LogsError};
pub use record::{serialize_record, validate_record};
pub use redaction::{is_sensitive_key, redact_text, sanitize_attributes, REDACTED};
