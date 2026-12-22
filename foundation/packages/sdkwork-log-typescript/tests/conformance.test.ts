import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  buildError,
  canonicalJson,
  finalizeContextPack,
  fingerprint,
  isSensitiveKey,
  redactText,
  sanitizeAttributes,
  serializeRecord,
  sha256Hex,
  validateContextPack,
  validateRecord,
  verifyContentHash,
} from "../src/index.js";

type Fixture = { args: Record<string, unknown>; output: unknown };
const fixtures = JSON.parse(
  fs.readFileSync(path.resolve(process.cwd(), "../../specs/conformance/fixtures.json"), "utf8"),
) as Record<string, Record<string, Fixture[]>>;

function each(moduleName: string, operation: string, run: (fixture: Fixture) => void): void {
  test(`${moduleName}.${operation}`, () => {
    for (const fixture of fixtures[moduleName][operation]) {
      run(fixture);
    }
  });
}

each("redaction", "is_sensitive_key", (fixture) => {
  assert.equal(isSensitiveKey(String(fixture.args.key)), fixture.output);
});
each("redaction", "redact_text", (fixture) => {
  assert.equal(redactText(String(fixture.args.text)), fixture.output);
});
each("redaction", "sanitize_attributes", (fixture) => {
  assert.deepEqual(sanitizeAttributes(fixture.args.attributes), fixture.output);
});
each("canonical", "canonical_json", (fixture) => {
  assert.equal(canonicalJson(fixture.args.value), fixture.output);
});
each("canonical", "sha256_hex", (fixture) => {
  assert.equal(sha256Hex(String(fixture.args.text)), fixture.output);
});
each("error", "fingerprint", (fixture) => {
  assert.equal(
    fingerprint(
      String(fixture.args.code),
      String(fixture.args.type),
      fixture.args.operation_id as string | null,
      fixture.args.first_frame as Record<string, unknown> | null,
    ),
    fixture.output,
  );
});
each("error", "build_error", (fixture) => {
  assert.deepEqual(
    buildError(fixture.args.parts, fixture.args.operation_id as string | null),
    fixture.output,
  );
});
each("record", "validate_record", (fixture) => {
  assert.deepEqual(validateRecord(fixture.args.record), fixture.output);
});
each("record", "serialize_record", (fixture) => {
  assert.equal(serializeRecord(fixture.args.record), fixture.output);
});
each("context_pack", "finalize_context_pack", (fixture) => {
  assert.deepEqual(finalizeContextPack(fixture.args.pack), fixture.output);
});
each("context_pack", "verify_content_hash", (fixture) => {
  assert.equal(verifyContentHash(fixture.args.pack), fixture.output);
});
each("context_pack", "validate_context_pack", (fixture) => {
  assert.deepEqual(validateContextPack(fixture.args.pack), fixture.output);
});
