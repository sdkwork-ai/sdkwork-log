package logs

var contextPackRequiredFields = []string{
	"schemaVersion", "generatedAt", "profile", "budget", "traceId", "incident",
	"serviceContext", "correlation", "evidence", "redaction", "provenance", "contentHash",
}

var contextPackProfiles = map[string]bool{
	"compact": true, "standard": true, "deep": true, "custom": true,
}

func withoutHashAndGeneration(pack map[string]any) map[string]any {
	result := make(map[string]any, len(pack))
	for key, value := range pack {
		if key != "contentHash" && key != "generatedAt" {
			result[key] = value
		}
	}
	return result
}

func computeContentHash(pack map[string]any) string {
	return "sha256:" + SHA256Hex(CanonicalJSON(withoutHashAndGeneration(pack)))
}

// FinalizeContextPack returns a new pack with contentHash set.
func FinalizeContextPack(pack any) map[string]any {
	value, ok := pack.(map[string]any)
	if !ok {
		return nil
	}
	result := make(map[string]any, len(value)+1)
	for key, item := range value {
		result[key] = item
	}
	result["contentHash"] = computeContentHash(value)
	return result
}

// VerifyContentHash returns true only when contentHash matches the canonical pack content.
func VerifyContentHash(pack any) bool {
	value, ok := pack.(map[string]any)
	if !ok {
		return false
	}
	contentHash, ok := value["contentHash"].(string)
	if !ok {
		return false
	}
	return contentHash == computeContentHash(value)
}

// ValidateContextPack returns ordered context-pack violation codes; an empty slice means valid.
func ValidateContextPack(pack any) []string {
	value, _ := pack.(map[string]any)
	if value == nil {
		value = map[string]any{}
	}
	violations := make([]string, 0)

	for _, field := range contextPackRequiredFields {
		if item, exists := value[field]; !exists || item == nil {
			violations = append(violations, "missing:"+field)
		}
	}

	if schemaVersion, exists := value["schemaVersion"]; exists && schemaVersion != nil && schemaVersion != "sdkwork.log-context.v1" {
		violations = append(violations, "invalid:schemaVersion")
	}
	if profile, exists := value["profile"]; exists && profile != nil {
		profileString, ok := profile.(string)
		if !ok || !contextPackProfiles[profileString] {
			violations = append(violations, "invalid:profile")
		}
	}
	if redaction, exists := value["redaction"]; exists && redaction != nil {
		redactionMap, ok := redaction.(map[string]any)
		if !ok || redactionMap["applied"] != true {
			violations = append(violations, "invalid:redaction.applied")
		}
	}
	if provenance, exists := value["provenance"]; exists && provenance != nil {
		provenanceMap, ok := provenance.(map[string]any)
		if !ok || provenanceMap["contentTrust"] != "untrusted-data" {
			violations = append(violations, "invalid:provenance.contentTrust")
		}
	}
	if budget, exists := value["budget"]; exists && budget != nil {
		budgetMap, ok := budget.(map[string]any)
		if !ok {
			violations = append(violations, "invalid:budget")
		} else {
			maxTokens, maxOK := numberValue(budgetMap["maxTokens"])
			estimated, estimatedOK := numberValue(budgetMap["estimatedTokens"])
			if !maxOK || !estimatedOK || estimated > maxTokens {
				violations = append(violations, "invalid:budget")
			}
		}
	}
	if contentHash, exists := value["contentHash"]; exists && contentHash != nil {
		if _, ok := contentHash.(string); !ok || !VerifyContentHash(value) {
			violations = append(violations, "invalid:contentHash")
		}
	}

	return violations
}

func numberValue(value any) (float64, bool) {
	switch typed := value.(type) {
	case float64:
		return typed, true
	case float32:
		return float64(typed), true
	case int:
		return float64(typed), true
	case int64:
		return float64(typed), true
	default:
		return 0, false
	}
}
