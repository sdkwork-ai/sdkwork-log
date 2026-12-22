package logs

// Fingerprint computes the LOG_SPEC v1 deterministic error fingerprint.
func Fingerprint(code string, errorType string, operationID any, firstFrame any) string {
	var frame any
	if fields, ok := firstFrame.(map[string]any); ok {
		frame = []any{fields["function"], fields["file"], fields["line"]}
	}
	return "v1:" + SHA256Hex(CanonicalJSON([]any{code, errorType, operationID, frame}))
}

func nonEmptyString(value any) bool {
	text, ok := value.(string)
	return ok && len(text) > 0
}

// BuildError builds a canonical error object, or returns nil for invalid required parts.
func BuildError(parts any, operationID any) any {
	fields, ok := parts.(map[string]any)
	if !ok {
		return nil
	}
	code, typeOK := fields["code"].(string)
	errorType, typeMessage := fields["type"].(string)
	message, typeMsg := fields["message"].(string)
	if !typeOK || !typeMessage || !typeMsg || code == "" || errorType == "" || message == "" {
		return nil
	}

	result := map[string]any{"code": code, "type": errorType, "message": message}
	for _, key := range []string{"stack", "frames", "causes", "retryable", "escaped", "fatal"} {
		if value, exists := fields[key]; exists {
			result[key] = value
		}
	}
	if fatal, ok := result["fatal"].(bool); ok && fatal {
		result["escaped"] = true
	}

	var firstFrame any
	if frames, ok := fields["frames"].([]any); ok && len(frames) > 0 {
		for _, candidate := range frames {
			if frame, ok := candidate.(map[string]any); ok {
				if inApp, ok := frame["inApp"].(bool); ok && inApp {
					firstFrame = frame
					break
				}
			}
		}
		if firstFrame == nil {
			firstFrame = frames[0]
		}
	}
	result["fingerprint"] = Fingerprint(code, errorType, operationID, firstFrame)
	return result
}
