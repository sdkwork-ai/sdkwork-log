"""Canonical JSON and SHA-256 helpers for sdkwork-log."""

import hashlib
import json
from typing import Any


def canonical_json(value: Any) -> str:
    """Return compact, recursively key-sorted JSON compatible with RFC 8785."""
    return json.dumps(
        value,
        ensure_ascii=False,
        sort_keys=True,
        separators=(",", ":"),
        allow_nan=False,
    )


def sha256_hex(text: str) -> str:
    """Return lowercase SHA-256 hex of the UTF-8 encoding of text."""
    return hashlib.sha256(text.encode("utf-8")).hexdigest()
