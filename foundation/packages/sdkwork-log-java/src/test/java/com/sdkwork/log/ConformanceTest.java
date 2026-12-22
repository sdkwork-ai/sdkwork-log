package com.sdkwork.log;

import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

class ConformanceTest {
    private static final ObjectMapper MAPPER = new ObjectMapper();
    private static final JsonNode fixtures = loadFixtures();

    private static JsonNode loadFixtures() {
        try {
            return MAPPER.readTree(Files.readString(Path.of("../../specs/conformance/fixtures.json")));
        } catch (Exception exception) {
            throw new RuntimeException(exception);
        }
    }

    private static JsonNode cases(String module, String operation) {
        return fixtures.get(module).get(operation);
    }

    private static Object value(JsonNode node) {
        return MAPPER.convertValue(node, Object.class);
    }

    private static void same(Object expected, Object actual, String label) {
        if (expected instanceof JsonNode node) expected = value(node);
        if (actual instanceof JsonNode node) actual = value(node);
        String left = Canonical.canonicalJson(expected);
        String right = Canonical.canonicalJson(actual);
        assertTrue(left.equals(right), label + " expected " + left + " got " + right);
    }

    @Test
    void redactionIsSensitiveKey() {
        for (JsonNode fixture : cases("redaction", "is_sensitive_key")) {
            same(fixture.get("output"), Redaction.isSensitiveKey(fixture.get("args").get("key").asText()), "is_sensitive_key");
        }
    }

    @Test
    void redactionRedactText() {
        for (JsonNode fixture : cases("redaction", "redact_text")) {
            same(fixture.get("output"), Redaction.redactText(fixture.get("args").get("text").asText()), "redact_text");
        }
    }

    @Test
    void redactionSanitizeAttributes() {
        for (JsonNode fixture : cases("redaction", "sanitize_attributes")) {
            same(fixture.get("output"), Redaction.sanitizeAttributes(value(fixture.get("args").get("attributes"))), "sanitize_attributes");
        }
    }

    @Test
    void canonicalCanonicalJson() {
        for (JsonNode fixture : cases("canonical", "canonical_json")) {
            same(fixture.get("output"), Canonical.canonicalJson(value(fixture.get("args").get("value"))), "canonical_json");
        }
    }

    @Test
    void canonicalSha256Hex() {
        for (JsonNode fixture : cases("canonical", "sha256_hex")) {
            same(fixture.get("output"), Canonical.sha256Hex(fixture.get("args").get("text").asText()), "sha256_hex");
        }
    }

    @Test
    void errorFingerprint() {
        for (JsonNode fixture : cases("error", "fingerprint")) {
            JsonNode args = fixture.get("args");
            String operationId = args.hasNonNull("operation_id") ? args.get("operation_id").asText() : null;
            @SuppressWarnings("unchecked")
            Map<String, Object> firstFrame = args.hasNonNull("first_frame")
                ? (Map<String, Object>) value(args.get("first_frame")) : null;
            same(fixture.get("output"), Errors.fingerprint(args.get("code").asText(), args.get("type").asText(), operationId, firstFrame), "fingerprint");
        }
    }

    @Test
    void errorBuildError() {
        for (JsonNode fixture : cases("error", "build_error")) {
            JsonNode args = fixture.get("args");
            String operationId = args.hasNonNull("operation_id") ? args.get("operation_id").asText() : null;
            same(fixture.get("output"), Errors.buildError(value(args.get("parts")), operationId), "build_error");
        }
    }

    @Test
    void recordValidateRecord() {
        for (JsonNode fixture : cases("record", "validate_record")) {
            same(fixture.get("output"), Records.validateRecord(value(fixture.get("args").get("record"))), "validate_record");
        }
    }

    @Test
    void recordSerializeRecord() {
        for (JsonNode fixture : cases("record", "serialize_record")) {
            same(fixture.get("output"), Records.serializeRecord(value(fixture.get("args").get("record"))), "serialize_record");
        }
    }

    @Test
    void contextPackFinalizeContextPack() {
        for (JsonNode fixture : cases("context_pack", "finalize_context_pack")) {
            same(fixture.get("output"), ContextPacks.finalizeContextPack(value(fixture.get("args").get("pack"))), "finalize_context_pack");
        }
    }

    @Test
    void contextPackVerifyContentHash() {
        for (JsonNode fixture : cases("context_pack", "verify_content_hash")) {
            same(fixture.get("output"), ContextPacks.verifyContentHash(value(fixture.get("args").get("pack"))), "verify_content_hash");
        }
    }

    @Test
    void contextPackValidateContextPack() {
        for (JsonNode fixture : cases("context_pack", "validate_context_pack")) {
            same(fixture.get("output"), ContextPacks.validateContextPack(value(fixture.get("args").get("pack"))), "validate_context_pack");
        }
    }
}
