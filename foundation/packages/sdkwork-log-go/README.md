# sdkwork-log-go

Cross-language SDKWork logging primitives for Go.

- Contract version: `0.1.0`
- Module: `github.com/sdkwork/sdkwork-log-go`
- Package: `logs`
- Runtime dependencies: standard library only

## Install

```bash
go get github.com/sdkwork/sdkwork-log-go
```

For local development:

```bash
cd packages/sdkwork-log-go
go test ./...
```

## Usage

```go
package main

import (
    "fmt"
    logs "github.com/sdkwork/sdkwork-log-go"
)

func main() {
    err := logs.BuildError(map[string]any{
        "code": "50001", "type": "RepositoryError", "message": "load failed",
    }, "datacenter.overview.retrieve")
    record := map[string]any{
        "timestamp": "2026-12-22T06:47:24.984Z",
        "level": "ERROR",
        "message": "datacenter overview query failed",
        "service": "example-backend",
        "serviceVersion": "0.1.0",
        "environment": "production",
        "instance": "7f3c8b7e-2e43-4e2a-9e5e-9c2a1d3f4b6a",
        "logger": "example.repository",
        "event": "datacenter.overview.load_failed",
        "traceId": "a7a462ed-6c34-42d8-9cf7-165b7f40ebc4",
        "error": err,
    }
    fmt.Print(logs.SerializeRecord(record))
}
```

Exports: `IsSensitiveKey`, `RedactText`, `SanitizeAttributes`, `CanonicalJSON`, `SHA256Hex`,
`Fingerprint`, `BuildError`, `ValidateRecord`, `SerializeRecord`, `FinalizeContextPack`,
`VerifyContentHash`, `ValidateContextPack`.

## Verification

```bash
go test ./...
```

Tests load `../../specs/conformance/fixtures.json` and run all 12 shared operations.
