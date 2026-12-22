import json
import sys
import unittest
from pathlib import Path

PACKAGE_ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE_ROOT))

from sdkwork_log import (  # noqa: E402
    build_error,
    canonical_json,
    finalize_context_pack,
    fingerprint,
    is_sensitive_key,
    redact_text,
    sanitize_attributes,
    serialize_record,
    sha256_hex,
    validate_context_pack,
    validate_record,
    verify_content_hash,
)

FIXTURES = json.loads(
    (PACKAGE_ROOT.parents[1] / "specs" / "conformance" / "fixtures.json").read_text(
        encoding="utf-8"
    )
)


class ConformanceTest(unittest.TestCase):
    def test_redaction_is_sensitive_key(self):
        for fixture in FIXTURES["redaction"]["is_sensitive_key"]:
            self.assertEqual(is_sensitive_key(fixture["args"]["key"]), fixture["output"])

    def test_redaction_redact_text(self):
        for fixture in FIXTURES["redaction"]["redact_text"]:
            self.assertEqual(redact_text(fixture["args"]["text"]), fixture["output"])

    def test_redaction_sanitize_attributes(self):
        for fixture in FIXTURES["redaction"]["sanitize_attributes"]:
            self.assertEqual(
                sanitize_attributes(fixture["args"]["attributes"]), fixture["output"]
            )

    def test_canonical_canonical_json(self):
        for fixture in FIXTURES["canonical"]["canonical_json"]:
            self.assertEqual(canonical_json(fixture["args"]["value"]), fixture["output"])

    def test_canonical_sha256_hex(self):
        for fixture in FIXTURES["canonical"]["sha256_hex"]:
            self.assertEqual(sha256_hex(fixture["args"]["text"]), fixture["output"])

    def test_error_fingerprint(self):
        for fixture in FIXTURES["error"]["fingerprint"]:
            args = fixture["args"]
            self.assertEqual(
                fingerprint(
                    args["code"], args["type"], args["operation_id"], args["first_frame"]
                ),
                fixture["output"],
            )

    def test_error_build_error(self):
        for fixture in FIXTURES["error"]["build_error"]:
            args = fixture["args"]
            self.assertEqual(
                build_error(args["parts"], args["operation_id"]), fixture["output"]
            )

    def test_record_validate_record(self):
        for fixture in FIXTURES["record"]["validate_record"]:
            self.assertEqual(validate_record(fixture["args"]["record"]), fixture["output"])

    def test_record_serialize_record(self):
        for fixture in FIXTURES["record"]["serialize_record"]:
            self.assertEqual(serialize_record(fixture["args"]["record"]), fixture["output"])

    def test_context_pack_finalize_context_pack(self):
        for fixture in FIXTURES["context_pack"]["finalize_context_pack"]:
            self.assertEqual(
                finalize_context_pack(fixture["args"]["pack"]), fixture["output"]
            )

    def test_context_pack_verify_content_hash(self):
        for fixture in FIXTURES["context_pack"]["verify_content_hash"]:
            self.assertEqual(verify_content_hash(fixture["args"]["pack"]), fixture["output"])

    def test_context_pack_validate_context_pack(self):
        for fixture in FIXTURES["context_pack"]["validate_context_pack"]:
            self.assertEqual(
                validate_context_pack(fixture["args"]["pack"]), fixture["output"]
            )


if __name__ == "__main__":
    unittest.main()
