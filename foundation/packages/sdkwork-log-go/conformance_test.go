package logs

import (
	"encoding/json"
	"os"
	"reflect"
	"testing"
)

type fixture struct {
	Args   map[string]any `json:"args"`
	Output any            `json:"output"`
}

var fixtures map[string]map[string][]fixture

func TestMain(m *testing.M) {
	data, err := os.ReadFile("../../specs/conformance/fixtures.json")
	if err != nil {
		panic(err)
	}
	var root map[string]json.RawMessage
	if err := json.Unmarshal(data, &root); err != nil {
		panic(err)
	}
	fixtures = map[string]map[string][]fixture{}
	for module, raw := range root {
		if module == "version" {
			continue
		}
		var operations map[string][]fixture
		if err := json.Unmarshal(raw, &operations); err != nil {
			panic(err)
		}
		fixtures[module] = operations
	}
	os.Exit(m.Run())
}

func each(t *testing.T, module string, operation string, run func(fixture)) {
	t.Helper()
	for _, item := range fixtures[module][operation] {
		run(item)
	}
}

func toStrings(value any) []string {
	items, _ := value.([]any)
	result := make([]string, 0, len(items))
	for _, item := range items {
		result = append(result, item.(string))
	}
	return result
}

func TestRedactionIsSensitiveKey(t *testing.T) {
	each(t, "redaction", "is_sensitive_key", func(item fixture) {
		if got := IsSensitiveKey(item.Args["key"].(string)); got != item.Output {
			t.Fatalf("got %v want %v", got, item.Output)
		}
	})
}

func TestRedactionRedactText(t *testing.T) {
	each(t, "redaction", "redact_text", func(item fixture) {
		if got := RedactText(item.Args["text"].(string)); got != item.Output {
			t.Fatalf("got %v want %v", got, item.Output)
		}
	})
}

func TestRedactionSanitizeAttributes(t *testing.T) {
	each(t, "redaction", "sanitize_attributes", func(item fixture) {
		if got := SanitizeAttributes(item.Args["attributes"]); !reflect.DeepEqual(got, item.Output) {
			t.Fatalf("got %#v want %#v", got, item.Output)
		}
	})
}

func TestCanonicalCanonicalJSON(t *testing.T) {
	each(t, "canonical", "canonical_json", func(item fixture) {
		if got := CanonicalJSON(item.Args["value"]); got != item.Output {
			t.Fatalf("got %q want %q", got, item.Output)
		}
	})
}

func TestCanonicalSHA256Hex(t *testing.T) {
	each(t, "canonical", "sha256_hex", func(item fixture) {
		if got := SHA256Hex(item.Args["text"].(string)); got != item.Output {
			t.Fatalf("got %v want %v", got, item.Output)
		}
	})
}

func TestErrorFingerprint(t *testing.T) {
	each(t, "error", "fingerprint", func(item fixture) {
		got := Fingerprint(
			item.Args["code"].(string),
			item.Args["type"].(string),
			item.Args["operation_id"],
			item.Args["first_frame"],
		)
		if got != item.Output {
			t.Fatalf("got %v want %v", got, item.Output)
		}
	})
}

func TestErrorBuildError(t *testing.T) {
	each(t, "error", "build_error", func(item fixture) {
		got := BuildError(item.Args["parts"], item.Args["operation_id"])
		if !reflect.DeepEqual(got, item.Output) {
			t.Fatalf("got %#v want %#v", got, item.Output)
		}
	})
}

func TestRecordValidateRecord(t *testing.T) {
	each(t, "record", "validate_record", func(item fixture) {
		got := ValidateRecord(item.Args["record"])
		if !reflect.DeepEqual(got, toStrings(item.Output)) {
			t.Fatalf("got %#v want %#v", got, item.Output)
		}
	})
}

func TestRecordSerializeRecord(t *testing.T) {
	each(t, "record", "serialize_record", func(item fixture) {
		if got := SerializeRecord(item.Args["record"]); got != item.Output {
			t.Fatalf("got %q want %q", got, item.Output)
		}
	})
}

func TestContextPackFinalizeContextPack(t *testing.T) {
	each(t, "context_pack", "finalize_context_pack", func(item fixture) {
		got := FinalizeContextPack(item.Args["pack"])
		if !reflect.DeepEqual(map[string]any(got), item.Output) {
			t.Fatalf("got %#v want %#v", got, item.Output)
		}
	})
}

func TestContextPackVerifyContentHash(t *testing.T) {
	each(t, "context_pack", "verify_content_hash", func(item fixture) {
		if got := VerifyContentHash(item.Args["pack"]); got != item.Output {
			t.Fatalf("got %v want %v", got, item.Output)
		}
	})
}

func TestContextPackValidateContextPack(t *testing.T) {
	each(t, "context_pack", "validate_context_pack", func(item fixture) {
		got := ValidateContextPack(item.Args["pack"])
		if !reflect.DeepEqual(got, toStrings(item.Output)) {
			t.Fatalf("got %#v want %#v", got, item.Output)
		}
	})
}
