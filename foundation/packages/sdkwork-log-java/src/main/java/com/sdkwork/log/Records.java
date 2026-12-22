package com.sdkwork.log;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Set;

public final class Records {
    private static final Set<String> LEVELS = Set.of("ERROR", "WARN", "INFO", "DEBUG", "TRACE");
    private static final List<String> BASE_FIELDS = List.of(
        "timestamp", "level", "message", "service", "serviceVersion", "environment", "instance", "logger"
    );

    private Records() {}

    @SuppressWarnings("unchecked")
    public static List<String> validateRecord(Object record) {
        Map<String, Object> value = record instanceof Map<?, ?> map
            ? (Map<String, Object>) map : Map.of();
        List<String> violations = new ArrayList<>();

        for (String field : BASE_FIELDS) {
            if (!nonEmptyString(value.get(field))) violations.add("missing:" + field);
        }

        Object levelValue = value.get("level");
        boolean hasLevel = nonEmptyString(levelValue);
        if (hasLevel && !LEVELS.contains(levelValue)) violations.add("invalid:level");

        if (value.containsKey("schemaVersion")
            && value.get("schemaVersion") != null
            && !"sdkwork.log.v1".equals(value.get("schemaVersion"))) {
            violations.add("invalid:schemaVersion");
        }

        if (hasLevel && ("WARN".equals(levelValue) || "ERROR".equals(levelValue))
            && !nonEmptyString(value.get("event"))) {
            violations.add("missing:event");
        }

        if (hasLevel && "ERROR".equals(levelValue)) {
            if (!nonEmptyString(value.get("traceId"))) violations.add("missing:traceId");
            if (!(value.get("error") instanceof Map<?, ?>)) {
                violations.add("missing:error");
            } else {
                Map<String, Object> error = (Map<String, Object>) value.get("error");
                for (String field : List.of("code", "type", "message")) {
                    if (!nonEmptyString(error.get(field))) violations.add("missing:error." + field);
                }
                boolean stackValid = nonEmptyString(error.get("stack"))
                    || ("unavailable".equals(error.get("stackState"))
                        && nonEmptyString(error.get("stackReason")));
                if (!stackValid) violations.add("missing:error.stack");
                if (Boolean.TRUE.equals(error.get("fatal"))
                    && !Boolean.TRUE.equals(error.get("escaped"))) {
                    violations.add("invalid:error.fatal");
                }
            }
        }

        return violations;
    }

    public static String serializeRecord(Object record) {
        return Canonical.canonicalJson(record) + "\n";
    }

    private static boolean nonEmptyString(Object value) {
        return value instanceof String text && !text.isEmpty();
    }
}
