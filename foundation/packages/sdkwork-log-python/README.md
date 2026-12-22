# sdkwork-log-python

Cross-language SDKWork logging primitives for Python.

- Contract version: `0.1.0`
- Distribution: `sdkwork-log-python`
- Import: `sdkwork_log`
- Runtime dependencies: none (standard library only)

## Install

```bash
pip install sdkwork-log-python
```

For local development from this repository:

```bash
cd packages/sdkwork-log-python
PYTHONPATH=. python3 -m unittest discover -s tests -v
```

## Usage

```python
from sdkwork_log import build_error, serialize_record, sha256_hex

err = build_error(
    {"code": "50001", "type": "RepositoryError", "message": "load failed"},
    "datacenter.overview.retrieve",
)
record = {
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
print(serialize_record(record), end="")
```

The package provides `redaction`, `canonical`, `error`, `record`, and `context_pack` modules.
It performs no I/O and never installs a logging handler.

## Verification

```bash
python3 -m unittest discover -s tests -v
```

Tests load `../../specs/conformance/fixtures.json` and run all 12 shared operations.
