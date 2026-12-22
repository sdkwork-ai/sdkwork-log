# Sdkwork.Log

Cross-language SDKWork logging primitives for .NET, implementing contract version **0.1.0**.
The package provides deterministic, host-neutral building blocks for canonical JSONL records,
structured errors and fingerprints, redaction, canonical JSON, and diagnostic context packs.
It installs no logger, performs no I/O, and writes nothing to stdout or stderr.

## Install

```bash
dotnet add package Sdkwork.Log
```

- Target framework: `net8.0`
- Namespace: `Sdkwork.Log`
- Package id: `Sdkwork.Log`

## Usage

```csharp
using System.Text.Json.Nodes;
using Sdkwork.Log;

JsonObject record = JsonNode.Parse("""
{
  "timestamp": "2026-12-22T06:47:24.984Z",
  "level": "INFO",
  "message": "started",
  "service": "orders",
  "serviceVersion": "1.0.0",
  "environment": "production",
  "instance": "i-1",
  "logger": "orders.App"
}
""")!.AsObject();

string[] violations = Records.ValidateRecord(record);
string jsonl = Records.SerializeRecord(record);

string masked = Redaction.RedactText("Authorization: Bearer abc.def-123");
// masked == "Authorization: Bearer [REDACTED]"

string hash = Canonical.Sha256Hex("hello");

JsonObject? error = Errors.BuildError(
    JsonNode.Parse("""{"code":"50001","type":"RepositoryError","message":"failed"}"""),
    "orders.retrieve");
```

JSON inputs and outputs use `System.Text.Json.Nodes.JsonNode` (`JsonObject`, `JsonArray`,
`JsonValue`). Every JSON-taking operation also has a `JsonElement` overload for callers working
with `JsonDocument`. JSON null is represented by a null `JsonNode`/`JsonObject`/`JsonArray`.
Inputs are never mutated.

## Operations

| Contract operation | .NET API |
| --- | --- |
| `redaction.is_sensitive_key` | `Redaction.IsSensitiveKey(string key)` |
| `redaction.redact_text` | `Redaction.RedactText(string text)` |
| `redaction.sanitize_attributes` | `Redaction.SanitizeAttributes(JsonNode? value)` |
| `canonical.canonical_json` | `Canonical.CanonicalJson(JsonNode? value)` |
| `canonical.sha256_hex` | `Canonical.Sha256Hex(string text)` |
| `error.fingerprint` | `Errors.Fingerprint(string code, string type, string? operationId, JsonNode? firstFrame)` |
| `error.build_error` | `Errors.BuildError(JsonNode? parts, string? operationId = null)` |
| `record.validate_record` | `Records.ValidateRecord(JsonNode? record)` |
| `record.serialize_record` | `Records.SerializeRecord(JsonNode? record)` |
| `context_pack.finalize_context_pack` | `ContextPacks.FinalizeContextPack(JsonNode? pack)` |
| `context_pack.verify_content_hash` | `ContextPacks.VerifyContentHash(JsonNode? pack)` |
| `context_pack.validate_context_pack` | `ContextPacks.ValidateContextPack(JsonNode? pack)` |

`ValidateRecord` and `ValidateContextPack` return the contract's ordered violation codes in a
`string[]`; an empty array means valid. `BuildError` returns `null` when `parts` is not an object
with non-empty string `code`, `type`, and `message`. `FinalizeContextPack` returns a new
`JsonObject` and throws `ArgumentException` when the pack is not an object.

Canonical JSON sorts object keys by UTF-16 code unit, emits no insignificant whitespace, keeps
non-ASCII characters unescaped, and does not escape `/`, `<`, `>`, or `&`. Numbers follow the
ECMAScript serialization required by RFC 8785.

## Verification

From this package directory:

```bash
dotnet test
```

or from the repository root:

```bash
dotnet test packages/sdkwork-log-csharp/Sdkwork.Log.Tests/Sdkwork.Log.Tests.csproj
```

The xUnit project exercises all 12 operations against the shared conformance fixtures, read from
`../../specs/conformance/fixtures.json` relative to this package.

## Contract References

- [Contract](../../specs/log.contract.json)
- [Conformance fixtures](../../specs/conformance/fixtures.json)
- [Naming aliases](../../specs/naming.aliases.json)

## License

MIT
