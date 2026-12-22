package com.sdkwork.log;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public final class Redaction {
    public static final String REDACTED = "[REDACTED]";
    private static final String[] SENSITIVE_MARKERS = {
        "password", "passwd", "secret", "token", "api_key", "apikey", "api-key",
        "authorization", "cookie", "private_key", "access_key", "credential",
        "verification_code", "verificationcode", "otp"
    };
    private static final Pattern BEARER_PATTERN =
        Pattern.compile("\\bBearer\\s+[A-Za-z0-9._~+/=-]+", Pattern.CASE_INSENSITIVE);
    private static final Pattern ASSIGNMENT_PATTERN =
        Pattern.compile("\\b(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)\\b(\\s*[:=]\\s*)([^\\s,;]+)", Pattern.CASE_INSENSITIVE);

    private Redaction() {}

    public static boolean isSensitiveKey(String key) {
        String lower = key.toLowerCase();
        for (String marker : SENSITIVE_MARKERS) {
            if (lower.contains(marker)) return true;
        }
        return false;
    }

    public static String redactText(String text) {
        Matcher bearer = BEARER_PATTERN.matcher(text);
        String result = bearer.replaceAll("Bearer [REDACTED]");
        Matcher assignment = ASSIGNMENT_PATTERN.matcher(result);
        return assignment.replaceAll("$1$2[REDACTED]");
    }

    public static Object sanitizeAttributes(Object value) {
        if (value instanceof String text) return redactText(text);
        if (value instanceof List<?> list) {
            List<Object> result = new ArrayList<>(list.size());
            for (Object item : list) result.add(sanitizeAttributes(item));
            return result;
        }
        if (value instanceof Map<?, ?> map) {
            Map<String, Object> result = new LinkedHashMap<>();
            for (Map.Entry<?, ?> entry : map.entrySet()) {
                String key = String.valueOf(entry.getKey());
                result.put(key, isSensitiveKey(key) ? REDACTED : sanitizeAttributes(entry.getValue()));
            }
            return result;
        }
        return value;
    }
}
