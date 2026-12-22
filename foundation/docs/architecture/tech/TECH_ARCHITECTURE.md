# sdkwork-log Technical Architecture

## Shape

```text
specs/log.contract.json          # single behavior authority
specs/naming.aliases.json         # native export names
specs/conformance/fixtures.json   # shared oracle
packages/sdkwork-log-<lang>/     # pure implementations of the contract
scripts/verify*.mjs               # contract, parity, coverage, suite gates
```

This is an embedded foundation library family under the host `sdkwork-log` repository
(`foundation/`). The host keeps its repository kind and application/request-log surfaces; this
family has no runnable application surface and no `agent.app.config.json`.

## Modules

| Module | Operations | Design |
| --- | --- | --- |
| `redaction` | `is_sensitive_key`, `redact_text`, `sanitize_attributes` | Pure string/JSON transforms; deterministic order; input never mutated. |
| `canonical` | `canonical_json`, `sha256_hex` | Compact sorted-key JSON and lowercase SHA-256; no I/O. |
| `error` | `fingerprint`, `build_error` | `v1:` SHA-256 over the contract tuple; invalid required parts return null. |
| `record` | `validate_record`, `serialize_record` | Ordered validation violations; canonical JSONL line with one LF. |
| `context_pack` | `finalize_context_pack`, `verify_content_hash`, `validate_context_pack` | Hash excludes `contentHash` and `generatedAt`; validation returns ordered violations. |

## Dependencies

- TypeScript runtime: no Node-only crypto dependency (pure synchronous SHA-256); test toolchain uses
  Node + TypeScript.
- Python: standard library only.
- Go: standard library only.
- Java: Jackson databind for JSON mapping; JUnit 5 for tests.
- C#: .NET 8 and System.Text.Json; xUnit for tests.
- PHP: PHP 8.2 standard library only.
- Rust: `serde_json`, `sha2`, and `regex` (focused dependencies).

No package imports an application, framework, database, generated SDK, or deployment module.

## Security Boundaries

- Redaction handles known secret markers and bearer/assignment patterns; it is a defense layer, not
  permission to send raw secrets to logs.
- The context pack validator checks structural requirements and hash integrity only. It does not
  make untrusted content trusted; `provenance.contentTrust: "untrusted-data"` remains mandatory.
- No package performs network or filesystem I/O in the contract.

## Conformance And Parity

Each package contains native tests that load the shared fixtures and compare semantic values. The
root `scripts/verify.mjs` runs contract checks, module parity, coverage thresholds, and every
available language suite. Release CI must execute all declared languages. A fixture or contract
change is incomplete until all seven packages pass.

## Extension

Add a language by creating `packages/sdkwork-log-<token>/`, adding its token to
`specs/log.contract.json`, adding export names to `specs/naming.aliases.json`, and adding a test
path to the coverage audit. Add an operation only with contract text, fixtures, aliases, and
implementations in every declared language.

## Versioning

Contract version, package versions, and fixture version are lockstep. The owning domain rules are
in `sdkwork-specs/LOG_SPEC.md`; the project-module rules are in
`sdkwork-specs/FOUNDATION_LIBRARY_SPEC.md`.
