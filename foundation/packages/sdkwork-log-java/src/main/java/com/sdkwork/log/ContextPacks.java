package com.sdkwork.log;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

public final class ContextPacks {
    private static final List<String> REQUIRED_FIELDS = List.of(
        "schemaVersion", "generatedAt", "profile", "budget", "traceId", "incident",
        "serviceContext", "correlation", "evidence", "redaction", "provenance", "contentHash"
    );
    private static final Set<String> PROFILES = Set.of("compact", "standard", "deep", "custom");

    private ContextPacks() {}

    @SuppressWarnings("unchecked")
    public static Map<String, Object> finalizeContextPack(Object pack) {
        if (!(pack instanceof Map<?, ?>)) {
            throw new IllegalArgumentException("context pack must be a JSON object");
        }
        Map<String, Object> source = (Map<String, Object>) pack;
        Map<String, Object> result = new LinkedHashMap<>(source);
        result.put("contentHash", computeHash(source));
        return result;
    }

    @SuppressWarnings("unchecked")
    public static boolean verifyContentHash(Object pack) {
        if (!(pack instanceof Map<?, ?> map)) return false;
        Object contentHash = ((Map<String, Object>) map).get("contentHash");
        if (!(contentHash instanceof String text)) return false;
        return text.equals(computeHash((Map<String, Object>) map));
    }

    @SuppressWarnings("unchecked")
    public static List<String> validateContextPack(Object pack) {
        Map<String, Object> value = pack instanceof Map<?, ?> map
            ? (Map<String, Object>) map : Map.of();
        List<String> violations = new ArrayList<>();

        for (String field : REQUIRED_FIELDS) {
            if (!value.containsKey(field) || value.get(field) == null) {
                violations.add("missing:" + field);
            }
        }

        if (value.get("schemaVersion") != null
            && !"sdkwork.log-context.v1".equals(value.get("schemaVersion"))) {
            violations.add("invalid:schemaVersion");
        }
        if (value.get("profile") != null
            && !(value.get("profile") instanceof String profile && PROFILES.contains(profile))) {
            violations.add("invalid:profile");
        }
        if (value.get("redaction") != null) {
            Object redaction = value.get("redaction");
            if (!(redaction instanceof Map<?, ?> map)
                || !Boolean.TRUE.equals(map.get("applied"))) {
                violations.add("invalid:redaction.applied");
            }
        }
        if (value.get("provenance") != null) {
            Object provenance = value.get("provenance");
            if (!(provenance instanceof Map<?, ?> map)
                || !"untrusted-data".equals(map.get("contentTrust"))) {
                violations.add("invalid:provenance.contentTrust");
            }
        }
        if (value.get("budget") != null) {
            Object budget = value.get("budget");
            boolean valid = budget instanceof Map<?, ?> map
                && map.get("maxTokens") instanceof Number max
                && map.get("estimatedTokens") instanceof Number estimated
                && estimated.doubleValue() <= max.doubleValue();
            if (!valid) violations.add("invalid:budget");
        }
        if (value.get("contentHash") != null) {
            Object contentHash = value.get("contentHash");
            if (!(contentHash instanceof String) || !verifyContentHash(value)) {
                violations.add("invalid:contentHash");
            }
        }

        return violations;
    }

    private static String computeHash(Map<String, Object> pack) {
        Map<String, Object> copy = new LinkedHashMap<>();
        for (Map.Entry<String, Object> entry : pack.entrySet()) {
            if (!"contentHash".equals(entry.getKey()) && !"generatedAt".equals(entry.getKey())) {
                copy.put(entry.getKey(), entry.getValue());
            }
        }
        return "sha256:" + Canonical.sha256Hex(Canonical.canonicalJson(copy));
    }
}
