"""Diagnostic context-pack integrity and validation helpers."""

from typing import Any

from .canonical import canonical_json, sha256_hex

REQUIRED_FIELDS = (
    "schemaVersion",
    "generatedAt",
    "profile",
    "budget",
    "traceId",
    "incident",
    "serviceContext",
    "correlation",
    "evidence",
    "redaction",
    "provenance",
    "contentHash",
)
PROFILES = {"compact", "standard", "deep", "custom"}


def _without_hash_and_generation(pack: dict[str, Any]) -> dict[str, Any]:
    return {key: value for key, value in pack.items() if key not in ("contentHash", "generatedAt")}


def _compute_hash(pack: dict[str, Any]) -> str:
    return "sha256:" + sha256_hex(canonical_json(_without_hash_and_generation(pack)))


def finalize_context_pack(pack: Any) -> dict[str, Any]:
    """Return a new pack with contentHash set."""
    if not isinstance(pack, dict):
        raise TypeError("context pack must be a JSON object")
    result = dict(pack)
    result["contentHash"] = _compute_hash(pack)
    return result


def verify_content_hash(pack: Any) -> bool:
    """Return true only when contentHash matches the canonical pack content."""
    if not isinstance(pack, dict) or not isinstance(pack.get("contentHash"), str):
        return False
    return pack["contentHash"] == _compute_hash(pack)


def validate_context_pack(pack: Any) -> list[str]:
    """Return ordered context-pack violation codes; [] means valid."""
    value = pack if isinstance(pack, dict) else {}
    violations: list[str] = []

    for field in REQUIRED_FIELDS:
        if field not in value or value[field] is None:
            violations.append(f"missing:{field}")

    if value.get("schemaVersion") is not None and value.get("schemaVersion") != "sdkwork.log-context.v1":
        violations.append("invalid:schemaVersion")
    if value.get("profile") is not None and value.get("profile") not in PROFILES:
        violations.append("invalid:profile")
    if value.get("redaction") is not None:
        redaction = value["redaction"]
        if not isinstance(redaction, dict) or redaction.get("applied") is not True:
            violations.append("invalid:redaction.applied")
    if value.get("provenance") is not None:
        provenance = value["provenance"]
        if not isinstance(provenance, dict) or provenance.get("contentTrust") != "untrusted-data":
            violations.append("invalid:provenance.contentTrust")
    if value.get("budget") is not None:
        budget = value["budget"]
        numeric = (
            isinstance(budget, dict)
            and isinstance(budget.get("maxTokens"), (int, float))
            and not isinstance(budget.get("maxTokens"), bool)
            and isinstance(budget.get("estimatedTokens"), (int, float))
            and not isinstance(budget.get("estimatedTokens"), bool)
        )
        if not numeric or budget["estimatedTokens"] > budget["maxTokens"]:
            violations.append("invalid:budget")
    if value.get("contentHash") is not None and not verify_content_hash(value):
        violations.append("invalid:contentHash")

    return violations
