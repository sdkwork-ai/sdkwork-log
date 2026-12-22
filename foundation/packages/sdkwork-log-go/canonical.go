// Package logs provides the Go implementation of the sdkwork-log contract.
package logs

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"strings"
)

// CanonicalJSON serializes a JSON-compatible value with sorted object keys,
// compact separators, and without HTML escaping.
func CanonicalJSON(value any) string {
	var buffer bytes.Buffer
	encoder := json.NewEncoder(&buffer)
	encoder.SetEscapeHTML(false)
	if err := encoder.Encode(value); err != nil {
		return ""
	}
	return strings.TrimSuffix(buffer.String(), "\n")
}

// SHA256Hex returns lowercase SHA-256 hex of the UTF-8 text.
func SHA256Hex(text string) string {
	sum := sha256.Sum256([]byte(text))
	return hex.EncodeToString(sum[:])
}
