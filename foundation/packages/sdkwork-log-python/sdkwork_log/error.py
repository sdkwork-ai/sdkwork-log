"""Canonical error construction and deterministic fingerprints."""

from typing import Any, Optional

from .canonical import canonical_json, sha256_hex


def fingerprint(
    code: str,
    error_type: str,
    operation_id: Optional[str],
    first_frame: Optional[dict[str, Any]],
) -> str:
    """Compute the LOG_SPEC v1 fingerprint."""
    frame = None
    if isinstance(first_frame, dict):
        frame = [first_frame.get("function"), first_frame.get("file"), first_frame.get("line")]
    return "v1:" + sha256_hex(canonical_json([code, error_type, operation_id, frame]))


def build_error(parts: Any, operation_id: Optional[str]) -> Optional[dict[str, Any]]:
    """Build a canonical error object or return None for invalid required parts."""
    if not isinstance(parts, dict):
        return None
    code, error_type, message = parts.get("code"), parts.get("type"), parts.get("message")
    if not all(isinstance(value, str) and value for value in (code, error_type, message)):
        return None

    result: dict[str, Any] = {"code": code, "type": error_type, "message": message}
    for key in ("stack", "frames", "causes", "retryable", "escaped", "fatal"):
        if key in parts:
            result[key] = parts[key]
    if result.get("fatal") is True:
        result["escaped"] = True

    frames = parts.get("frames") if isinstance(parts.get("frames"), list) else []
    first = next(
        (frame for frame in frames if isinstance(frame, dict) and frame.get("inApp") is True),
        frames[0] if frames else None,
    )
    result["fingerprint"] = fingerprint(
        code, error_type, operation_id, first if isinstance(first, dict) else None
    )
    return result
