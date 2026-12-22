package com.sdkwork.log;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public final class Errors {
    private Errors() {}

    public static String fingerprint(
        String code,
        String type,
        String operationId,
        Map<String, Object> firstFrame
    ) {
        Object frame = null;
        if (firstFrame != null) {
            List<Object> tuple = new ArrayList<>();
            tuple.add(firstFrame.get("function"));
            tuple.add(firstFrame.get("file"));
            tuple.add(firstFrame.get("line"));
            frame = tuple;
        }
        List<Object> values = new ArrayList<>();
        values.add(code);
        values.add(type);
        values.add(operationId);
        values.add(frame);
        return "v1:" + Canonical.sha256Hex(Canonical.canonicalJson(values));
    }

    @SuppressWarnings("unchecked")
    public static Object buildError(Object parts, String operationId) {
        if (!(parts instanceof Map<?, ?>)) return null;
        Map<String, Object> source = (Map<String, Object>) parts;
        Object code = source.get("code");
        Object type = source.get("type");
        Object message = source.get("message");
        if (!(code instanceof String codeText) || codeText.isEmpty()
            || !(type instanceof String typeText) || typeText.isEmpty()
            || !(message instanceof String messageText) || messageText.isEmpty()) {
            return null;
        }

        Map<String, Object> result = new LinkedHashMap<>();
        result.put("code", codeText);
        result.put("type", typeText);
        result.put("message", messageText);
        for (String key : List.of("stack", "frames", "causes", "retryable", "escaped", "fatal")) {
            if (source.containsKey(key)) result.put(key, source.get(key));
        }
        if (Boolean.TRUE.equals(result.get("fatal"))) result.put("escaped", true);

        Map<String, Object> firstFrame = null;
        if (source.get("frames") instanceof List<?> frames) {
            for (Object candidate : frames) {
                if (candidate instanceof Map<?, ?> frame && Boolean.TRUE.equals(frame.get("inApp"))) {
                    firstFrame = (Map<String, Object>) frame;
                    break;
                }
            }
            if (firstFrame == null && !frames.isEmpty() && frames.get(0) instanceof Map<?, ?> frame) {
                firstFrame = (Map<String, Object>) frame;
            }
        }
        result.put("fingerprint", fingerprint(codeText, typeText, operationId, firstFrame));
        return result;
    }
}
