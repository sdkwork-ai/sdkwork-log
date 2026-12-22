package logs

var levels = map[string]bool{"ERROR": true, "WARN": true, "INFO": true, "DEBUG": true, "TRACE": true}
var baseFields = []string{"timestamp", "level", "message", "service", "serviceVersion", "environment", "instance", "logger"}

// ValidateRecord returns ordered canonical-record violation codes; an empty slice means valid.
func ValidateRecord(record any) []string {
	value, _ := record.(map[string]any)
	if value == nil {
		value = map[string]any{}
	}
	violations := make([]string, 0)

	for _, field := range baseFields {
		if !nonEmptyString(value[field]) {
			violations = append(violations, "missing:"+field)
		}
	}

	level, hasLevelString := value["level"].(string)
	hasLevel := hasLevelString && len(level) > 0
	if hasLevel && !levels[level] {
		violations = append(violations, "invalid:level")
	}

	if schemaVersion, exists := value["schemaVersion"]; exists && schemaVersion != nil && schemaVersion != "sdkwork.log.v1" {
		violations = append(violations, "invalid:schemaVersion")
	}

	if hasLevel && (level == "WARN" || level == "ERROR") && !nonEmptyString(value["event"]) {
		violations = append(violations, "missing:event")
	}

	if hasLevel && level == "ERROR" {
		if !nonEmptyString(value["traceId"]) {
			violations = append(violations, "missing:traceId")
		}
		errorObject, ok := value["error"].(map[string]any)
		if !ok {
			violations = append(violations, "missing:error")
		} else {
			for _, field := range []string{"code", "type", "message"} {
				if !nonEmptyString(errorObject[field]) {
					violations = append(violations, "missing:error."+field)
				}
			}
			stackValid := nonEmptyString(errorObject["stack"])
			if !stackValid && errorObject["stackState"] == "unavailable" && nonEmptyString(errorObject["stackReason"]) {
				stackValid = true
			}
			if !stackValid {
				violations = append(violations, "missing:error.stack")
			}
			if fatal, ok := errorObject["fatal"].(bool); ok && fatal {
				escaped, _ := errorObject["escaped"].(bool)
				if !escaped {
					violations = append(violations, "invalid:error.fatal")
				}
			}
		}
	}

	return violations
}

// SerializeRecord returns one canonical JSONL record with its terminating LF.
func SerializeRecord(record any) string {
	return CanonicalJSON(record) + "\n"
}
