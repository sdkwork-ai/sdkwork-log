package logs

import (
	"regexp"
	"strings"
)

const redacted = "[REDACTED]"

var sensitiveMarkers = []string{
	"password", "passwd", "secret", "token", "api_key", "apikey", "api-key",
	"authorization", "cookie", "private_key", "access_key", "credential",
	"verification_code", "verificationcode", "otp",
}

var bearerPattern = regexp.MustCompile(`(?i)\bBearer\s+[A-Za-z0-9._~+/=-]+`)
var assignmentPattern = regexp.MustCompile(`(?i)\b(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)\b(\s*[:=]\s*)([^\s,;]+)`)

// IsSensitiveKey returns true when the lowercased key contains a credential marker.
func IsSensitiveKey(key string) bool {
	lower := strings.ToLower(key)
	for _, marker := range sensitiveMarkers {
		if strings.Contains(lower, marker) {
			return true
		}
	}
	return false
}

// RedactText masks bearer tokens and secret-like assignments.
func RedactText(text string) string {
	result := bearerPattern.ReplaceAllString(text, "Bearer [REDACTED]")
	return assignmentPattern.ReplaceAllString(result, "${1}${2}"+redacted)
}

// SanitizeAttributes recursively copies JSON-like attributes, redacting sensitive entries.
func SanitizeAttributes(value any) any {
	switch typed := value.(type) {
	case string:
		return RedactText(typed)
	case []any:
		result := make([]any, len(typed))
		for index, item := range typed {
			result[index] = SanitizeAttributes(item)
		}
		return result
	case map[string]any:
		result := make(map[string]any, len(typed))
		for key, item := range typed {
			if IsSensitiveKey(key) {
				result[key] = redacted
			} else {
				result[key] = SanitizeAttributes(item)
			}
		}
		return result
	default:
		return value
	}
}
