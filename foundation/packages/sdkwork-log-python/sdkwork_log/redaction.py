"""Redaction helpers for log/error surfaces."""

import re
from typing import Any

REDACTED = "[REDACTED]"
SENSITIVE_MARKERS = (
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "cookie",
    "private_key",
    "access_key",
    "credential",
    "verification_code",
    "verificationcode",
    "otp",
)
BEARER_PATTERN = re.compile(r"\bBearer\s+[A-Za-z0-9._~+/=-]+", re.IGNORECASE)
ASSIGNMENT_PATTERN = re.compile(
    r"\b(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)\b"
    r"(\s*[:=]\s*)([^\s,;]+)",
    re.IGNORECASE,
)


def is_sensitive_key(key: str) -> bool:
    """Return true when a lowercased key contains a credential marker."""
    lower = key.lower()
    return any(marker in lower for marker in SENSITIVE_MARKERS)


def redact_text(text: str) -> str:
    """Mask bearer tokens and secret-like assignments."""
    text = BEARER_PATTERN.sub("Bearer [REDACTED]", text)
    return ASSIGNMENT_PATTERN.sub(
        lambda match: f"{match.group(1)}{match.group(2)}{REDACTED}", text
    )


def sanitize_attributes(value: Any) -> Any:
    """Recursively copy JSON-like attributes, redacting sensitive entries."""
    if isinstance(value, str):
        return redact_text(value)
    if isinstance(value, list):
        return [sanitize_attributes(item) for item in value]
    if isinstance(value, dict):
        return {
            key: REDACTED if is_sensitive_key(str(key)) else sanitize_attributes(item)
            for key, item in value.items()
        }
    return value
