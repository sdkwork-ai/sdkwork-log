# sdkwork-log-rust

Rust implementation of the `sdkwork-log` foundation library (contract version `0.1.0`).

The crate provides deterministic, side-effect-free primitives for canonical JSONL log records,
structured error objects and fingerprints, redaction, RFC 8785-oriented canonical JSON and SHA-256,
and diagnostic context-pack hashing and validation. It does not install a logger, write to
stdout/stderr, perform I/O, or keep hidden global state.

## Requirements

- Rust 1.85 or newer (edition 2021)
- Workspace member of the repository root `Cargo.toml`

## Install And Import

From another workspace member, use the package name and import the crate as
`sdkwork_log_rust`:

```toml
[workspace.dependencies]
sdkwork-log-rust = { path = "packages/sdkwork-log-rust" }
```

```toml
[dependencies]
sdkwork-log-rust = { workspace = true }
```

```rust
use sdkwork_log_rust::{canonical_json, finalize_context_pack, verify_content_hash};
```

The crate is not published to a registry by this repository state. The package name is
`sdkwork-log-rust`; the library target is `sdkwork_log_rust`.

## Usage

```rust
use serde_json::json;
use sdkwork_log_rust::{
    build_error, canonical_json, finalize_context_pack, is_sensitive_key, redact_text,
    validate_record, verify_content_hash,
};

let value = json!({"b": 1, "a": [true, null, "café <>&/\n"]});
assert_eq!(
    canonical_json(&value),
    "{\"a\":[true,null,\"café <>&/\\n\"],\"b\":1}"
);

assert!(is_sensitive_key("Authorization"));
assert_eq!(
    redact_text("Authorization: Bearer canary.token"),
    "Authorization: Bearer [REDACTED]"
);

let parts = json!({
    "code": "50001",
    "type": "RepositoryError",
    "message": "failed to load datacenter overview"
});
let error = build_error(&parts, Some("datacenter.overview.retrieve"))
    .expect("required error fields are present");
assert!(error["fingerprint"].as_str().is_some_and(|value| value.starts_with("v1:")));

let record = json!({
    "timestamp": "2026-12-22T06:47:24.984Z",
    "level": "INFO",
    "message": "hello",
    "service": "sdkwork-example",
    "serviceVersion": "0.1.0",
    "environment": "production",
    "instance": "instance-1",
    "logger": "sdkwork_example::main"
});
assert!(validate_record(&record).is_empty());

let pack = json!({
    "schemaVersion": "sdkwork.log-context.v1",
    "generatedAt": "2026-12-22T06:48:02.120Z"
});
let finalized = finalize_context_pack(&pack).expect("pack is an object");
assert!(verify_content_hash(&finalized));
```

## Public Surface

All operations from `specs/log.contract.json` are exported at the crate root and from their
module. JSON-like inputs use `serde_json::Value`; field names and value shapes match the shared
contract and fixtures.

| Contract operation | Rust function | Return behavior |
| --- | --- | --- |
| `redaction.is_sensitive_key` | `is_sensitive_key(&str) -> bool` | Case-insensitive marker match |
| `redaction.redact_text` | `redact_text(&str) -> String` | Masks bearer tokens and secret assignments |
| `redaction.sanitize_attributes` | `sanitize_attributes(&Value) -> Value` | Deep copy with sensitive keys/strings redacted |
| `canonical.canonical_json` | `canonical_json(&Value) -> String` | Compact canonical JSON with UTF-16 key order |
| `canonical.sha256_hex` | `sha256_hex(&str) -> String` | Lowercase SHA-256 of UTF-8 text |
| `error.fingerprint` | `fingerprint(&str, &str, Option<&str>, Option<&Value>) -> String` | `v1:`-prefixed deterministic fingerprint |
| `error.build_error` | `build_error(&Value, Option<&str>) -> Option<Value>` | `None` when required parts are invalid |
| `record.validate_record` | `validate_record(&Value) -> Vec<String>` | Ordered violation codes; empty means valid |
| `record.serialize_record` | `serialize_record(&Value) -> String` | Canonical JSON plus one terminating LF |
| `context_pack.finalize_context_pack` | `finalize_context_pack(&Value) -> Result<Value, LogsError>` | New pack with `contentHash`; error for non-objects |
| `context_pack.verify_content_hash` | `verify_content_hash(&Value) -> bool` | True only for a matching string `contentHash` |
| `context_pack.validate_context_pack` | `validate_context_pack(&Value) -> Vec<String>` | Ordered violation codes; empty means valid |

The error type is `sdkwork_log_rust::LogsError`; it implements `std::error::Error`. Invalid
record, context-pack, and error-part inputs return violation lists, `None`, `false`, or `Err`
instead of panicking. There is no `unsafe` code.

The crate has no public global mutable cache. Compiled redaction regexes are immutable `OnceLock`
statics. Network, filesystem, environment, clock, locale, and logger state do not affect any
result.

### Behavior Notes

- `canonical_json` sorts object keys by UTF-16 code units as specified by RFC 8785, preserves
  non-ASCII text, and escapes only JSON-required characters. Numbers use ECMAScript formatting
  (for example `1e+21`, `1e-7`, and `0` for negative zero).
- `fingerprint` hashes canonical JSON of
  `[code, type, operation_id_or_null, [function, file, line] or null]`.
- `build_error` copies present optional fields `stack`, `frames`, `causes`, `retryable`, `escaped`,
  and `fatal`; `fatal: true` forces `escaped: true`. It ignores unknown fields.
- `validate_record` and `validate_context_pack` return violation codes in the exact order defined
  by `specs/log.contract.json`.
- `finalize_context_pack` and `verify_content_hash` exclude both `contentHash` and `generatedAt`
  from the hashed content.

## Dependencies

| Dependency | Purpose |
| --- | --- |
| `serde_json` | JSON-like `Value` inputs and deep-equal object/array outputs |
| `sha2` | SHA-256 for `sha256_hex`, error fingerprints, and context-pack hashes |
| `regex` | Bearer-token and secret-assignment redaction |
| `ryu-js` | ECMAScript-compliant `Number::toString` formatting required by RFC 8785 |

Dependency versions are declared in `Cargo.toml`. The package does not depend on application,
framework, database, generated SDK, or deployment modules.

## Tests

From this package directory:

```bash
cargo test
```

From the repository root:

```bash
cargo test -p sdkwork-log-rust
```

`tests/conformance.rs` reads `../../specs/conformance/fixtures.json` and executes every fixture
for all 12 contract operations. Module unit tests cover native edge cases in addition to the shared
oracle. The package has no test-only runtime dependencies.

## Contract

- Contract: `../../specs/log.contract.json`
- Fixtures: `../../specs/conformance/fixtures.json`
- Naming aliases: `../../specs/naming.aliases.json`

Behavior changes must update the shared contract, fixtures, aliases, all language packages, and
the package READMEs together.

## License

MIT
