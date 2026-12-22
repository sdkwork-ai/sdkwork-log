# @sdkwork/log

Cross-language SDKWork logging primitives for TypeScript/JavaScript.

- Contract version: `0.1.0`
- npm package: `@sdkwork/log`
- Runtime dependencies: none (pure synchronous SHA-256, Web `TextEncoder`)
- Exports: root plus `./redaction`, `./canonical`, `./error`, `./record`, `./context_pack`

## Install

```bash
pnpm add @sdkwork/log
```

For local development:

```bash
cd packages/sdkwork-log-typescript
pnpm install
pnpm test
```

## Usage

```ts
import {
  buildError,
  serializeRecord,
  type JsonValue,
} from "@sdkwork/log";

const error = buildError(
  { code: "50001", type: "RepositoryError", message: "load failed" },
  "datacenter.overview.retrieve",
);
const record = {
  timestamp: "2026-12-22T06:47:24.984Z",
  level: "ERROR",
  message: "datacenter overview query failed",
  service: "example-backend",
  serviceVersion: "0.1.0",
  environment: "production",
  instance: "7f3c8b7e-2e43-4e2a-9e5e-9c2a1d3f4b6a",
  logger: "example.repository",
  event: "datacenter.overview.load_failed",
  traceId: "a7a462ed-6c34-42d8-9cf7-165b7f40ebc4",
  error,
} satisfies Record<string, JsonValue | ReturnType<typeof buildError>>;
process.stdout.write(serializeRecord(record));
```

The package performs no I/O and never installs a logger. Host applications own sinks, transport,
configuration, and retention.

## Verification

```bash
pnpm test
```

Tests load `../../specs/conformance/fixtures.json` and run all 12 shared operations.
