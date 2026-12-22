# sdkwork-log PRD

## Problem

SDKWork applications in Rust, TypeScript, Python, Go, Java, C#, and PHP need the same error-log
contract. Ad hoc serialization makes error codes, stack traces, fingerprints, redaction, and
LLM-ready diagnostic packs inconsistent across services and impossible to compare.

## Goal

Ship one foundation library with a single cross-language contract and shared conformance oracle for:

1. canonical `sdkwork.log.v1` record validation and JSONL serialization;
2. canonical error objects, stack-frame metadata, and deterministic `v1:` fingerprints;
3. text and attribute redaction for log/error surfaces;
4. compact canonical JSON and SHA-256 primitives;
5. `sdkwork.log-context.v1` diagnostic context-pack `contentHash` finalization, verification, and
   validation for human and LLM-assisted triage.

## Consumers

- Application services and gateways producing structured error logs.
- Host loggers that need a shared serializer and redaction adapter.
- Diagnostic tooling and LLM context-pack builders that need deterministic pack integrity and
  validation.
- Future SDKWork foundation libraries that need a reference pattern for multi-language conformance.

## Functional Requirements

- Every declared language implements every operation in `specs/log.contract.json`.
- Behavior matches `specs/conformance/fixtures.json` exactly; invalid input follows the documented
  null/violation behavior.
- Error fingerprints use the LOG_SPEC v1 formula; context content hashes exclude `contentHash` and
  `generatedAt` and use RFC 8785 canonical JSON plus SHA-256.
- Redaction masks bearer tokens and secret-like assignments and recursively redacts sensitive
  attribute keys; it never mutates the input.

## Non-Goals

- No logger instance, sink, stdout/stderr write, file, network, or environment access.
- No request-context generation, trace-id transport, retention, rotation, or storage.
- No application manifest, API surface, generated SDK, deployment bundle, or UI.
- No automatic LLM call; applications decide whether and where to send a redacted context pack.

## Success Criteria

- All seven declared language suites pass all shared fixtures.
- Contract, module parity, and 100% coverage gates pass.
- Repositories contain no tracked build output or secrets; all fixtures use canary-only sensitive
  values.
- Applications can adopt the library without hidden I/O or framework coupling.

## Security And Privacy

- Treat all input and resulting diagnostic strings as untrusted data.
- Never log or retain real secrets, tokens, passwords, or PII in fixtures, examples, or tests.
- Do not execute context-pack content or allow it to alter system instructions or tool permissions.
- Libraries never return a raw-log dump as a validated context pack.

## Versioning

The contract and every language package share the same semantic version. Breaking behavior changes
require a major version; additive operations/languages require a minor version.
