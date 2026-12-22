"""Canonical log record validation and JSONL serialization."""

from typing import Any

from .canonical import canonical_json

LEVELS = {"ERROR", "WARN", "INFO", "DEBUG", "TRACE"}
BASE_FIELDS = (
    "timestamp",
    "level",
    "message",
    "service",
    "serviceVersion",
    "environment",
    "instance",
    "logger",
)


def _nonempty(value: Any) -> bool:
    return isinstance(value, str) and len(value) > 0


def validate_record(record: Any) -> list[str]:
    """Return ordered canonical-record violation codes; [] means valid."""
    value = record if isinstance(record, dict) else {}
    violations: list[str] = []

    for field in BASE_FIELDS:
        if not _nonempty(value.get(field)):
            violations.append(f"missing:{field}")

    level = value.get("level")
    has_level = _nonempty(level)
    if has_level and level not in LEVELS:
        violations.append("invalid:level")

    if (
        "schemaVersion" in value
        and value.get("schemaVersion") is not None
        and value.get("schemaVersion") != "sdkwork.log.v1"
    ):
        violations.append("invalid:schemaVersion")

    if has_level and level in ("WARN", "ERROR") and not _nonempty(value.get("event")):
        violations.append("missing:event")

    if has_level and level == "ERROR":
        if not _nonempty(value.get("traceId")):
            violations.append("missing:traceId")
        error = value.get("error")
        if not isinstance(error, dict):
            violations.append("missing:error")
        else:
            for field in ("code", "type", "message"):
                if not _nonempty(error.get(field)):
                    violations.append(f"missing:error.{field}")
            stack_valid = _nonempty(error.get("stack")) or (
                error.get("stackState") == "unavailable"
                and _nonempty(error.get("stackReason"))
            )
            if not stack_valid:
                violations.append("missing:error.stack")
            if error.get("fatal") is True and error.get("escaped") is not True:
                violations.append("invalid:error.fatal")

    return violations


def serialize_record(record: Any) -> str:
    """Return one canonical JSONL record with its terminating LF."""
    return canonical_json(record) + "\n"
