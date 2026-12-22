# sdkwork-log foundation library

embedded-foundation-library: true
host-repository: sdkwork-log
host-path: foundation/

Cross-language foundation library for canonical SDKWork log records, structured errors, redaction,
and versioned diagnostic context-pack primitives.

- **Version:** 0.1.0
- **Contract:** [`specs/log.contract.json`](specs/log.contract.json)
- **Fixtures:** [`specs/conformance/fixtures.json`](specs/conformance/fixtures.json)
- **Agent entry:** host [`../AGENTS.md`](../AGENTS.md)

## Purpose

`sdkwork-log` implements the reusable, host-neutral building blocks defined by
[`../../sdkwork-specs/LOG_SPEC.md`](../../sdkwork-specs/LOG_SPEC.md) and is the first foundation library
governed by [`../../sdkwork-specs/FOUNDATION_LIBRARY_SPEC.md`](../../sdkwork-specs/FOUNDATION_LIBRARY_SPEC.md).

It provides equivalent behavior in Rust, TypeScript, Python, Go, Java, C#, and PHP for:

- canonical JSONL record validation and serialization;
- structured error objects, error fingerprints, and stack-frame metadata;
- secret/assignment redaction and recursive attribute sanitization;
- deterministic RFC 8785-oriented canonical JSON and SHA-256;
- diagnostic context-pack `contentHash` finalization, verification, and validation.

Applications own logging sinks, transport, retention, configuration, and runtime context; this
library never installs a logger, writes to stdout/stderr, or performs I/O.

## Packages

| Language | Directory | Install / import | Test runner |
| --- | --- | --- | --- |
| Rust | [`packages/sdkwork-log-rust`](packages/sdkwork-log-rust) | crate `sdkwork-log-rust` | `cargo test` |
| TypeScript | [`packages/sdkwork-log-typescript`](packages/sdkwork-log-typescript) | `@sdkwork/log` | `pnpm test` |
| Python | [`packages/sdkwork-log-python`](packages/sdkwork-log-python) | distribution `sdkwork-log-python`; import `sdkwork_log` | `python3 -m unittest discover -s tests` |
| Go | [`packages/sdkwork-log-go`](packages/sdkwork-log-go) | module `github.com/sdkwork/sdkwork-log-go`; package `logs` | `go test ./...` |
| Java | [`packages/sdkwork-log-java`](packages/sdkwork-log-java) | `com.sdkwork:sdkwork-log-java` | `mvn -q test` |
| C# | [`packages/sdkwork-log-csharp`](packages/sdkwork-log-csharp) | NuGet `Sdkwork.Log` | `dotnet test` |
| PHP | [`packages/sdkwork-log-php`](packages/sdkwork-log-php) | Composer `sdkwork/log-php` | `php tests/ConformanceTest.php` |

Each package has its own README with install, usage, exports, and verification instructions.

## Contract Modules

| Module | Operations | Responsibility |
| --- | --- | --- |
| `redaction` | `is_sensitive_key`, `redact_text`, `sanitize_attributes` | Mask bearer tokens/secret assignments and recursively redact sensitive attributes. |
| `canonical` | `canonical_json`, `sha256_hex` | Compact sorted-key canonical JSON and lowercase SHA-256. |
| `error` | `fingerprint`, `build_error` | Deterministic `v1:` error fingerprints and canonical error objects. |
| `record` | `validate_record`, `serialize_record` | Canonical `sdkwork.log.v1` validation and single-line JSONL output. |
| `context_pack` | `finalize_context_pack`, `verify_content_hash`, `validate_context_pack` | `sdkwork.log-context.v1` integrity hash and validation for human/LLM triage packs. |

The contract text is authoritative for exact semantics and failure behavior. Shared fixtures cover
every operation in every declared language at 100% coverage.

## Scope And Non-Goals

- The library does not own log sinks, file rotation, retention, shipping, HTTP endpoints, or
  console formatting.
- It does not create request context, trace IDs, logger instances, application configuration, or
  deployment state.
- It does not replace `LOG_SPEC.md`; it is the cross-language primitive layer for that standard.
- The host repository owns its application/request-log surfaces; this family stays under
  `foundation/` and does not add `agent.app.config.json`, `apps/`, `apis/`, `sdks/`, or deployable
  `bin/` entrypoints.

## Repository Layout

```text
sdkwork-log/foundation/
  README.md
  CHANGELOG.md
  .gitignore
  Cargo.toml
  Cargo.lock
  package.json
  pnpm-workspace.yaml
  pnpm-lock.yaml
  specs/
    log.contract.json
    naming.aliases.json
    conformance/
      fixtures.json
      coverage-thresholds.json
  scripts/
    verify-contract.mjs
    check-modules.mjs
    audit-conformance-coverage.mjs
    verify.mjs
  packages/sdkwork-log-*/
  docs/
```

The host repository supplies the L1 baseline, `AGENTS.md`, `.sdkwork/`, license, GitHub workflow,
and release surfaces.

## Verification

```bash
cd foundation
pnpm install --frozen-lockfile
pnpm verify
```

This runs contract/fixture consistency, module parity, conformance coverage, and all declared
language suites available on the machine. In release CI, declared languages must not be skipped.
Local runs skip an unavailable toolchain with an explicit message only.

## Documentation Canon

- [docs/README.md](docs/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)

## License

MIT — see the host [`../LICENSE`](../LICENSE).

## Contributing

1. Update `specs/log.contract.json` and `specs/conformance/fixtures.json` first.
2. Update all seven declared language packages.
3. Run `pnpm verify`.
4. Update package READMEs and `CHANGELOG.md`.

Breaking contract changes require a major version bump and human review.
