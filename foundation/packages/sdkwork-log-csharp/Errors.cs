using System.Text.Json;
using System.Text.Json.Nodes;

namespace Sdkwork.Log;

/// <summary>Deterministic error fingerprints and canonical error-object construction.</summary>
public static class Errors
{
    private static readonly string[] OptionalFields =
    {
        "stack",
        "frames",
        "causes",
        "retryable",
        "escaped",
        "fatal",
    };

    private static readonly string[] FrameFields = { "function", "file", "line" };

    /// <summary>Compute the v1 deterministic error fingerprint.</summary>
    public static string Fingerprint(string code, string type, string? operationId, JsonNode? firstFrame)
    {
        JsonNode? frame = null;
        if (firstFrame is not null)
        {
            var frameValues = new JsonArray();
            if (firstFrame is JsonObject frameObject)
            {
                foreach (var field in FrameFields)
                {
                    frameValues.Add(
                        frameObject.TryGetPropertyValue(field, out var fieldValue)
                            ? fieldValue?.DeepClone()
                            : null);
                }
            }
            else
            {
                frameValues.Add(null);
                frameValues.Add(null);
                frameValues.Add(null);
            }

            frame = frameValues;
        }

        var tuple = new JsonArray();
        tuple.Add(JsonValue.Create(code));
        tuple.Add(JsonValue.Create(type));
        tuple.Add(operationId is null ? null : JsonValue.Create(operationId));
        tuple.Add(frame);

        return "v1:" + Canonical.Sha256Hex(Canonical.CanonicalJson(tuple));
    }

    /// <summary>Compute the v1 deterministic error fingerprint from a parsed JSON frame.</summary>
    public static string Fingerprint(string code, string type, string? operationId, JsonElement firstFrame)
    {
        return Fingerprint(code, type, operationId, JsonNode.Parse(firstFrame.GetRawText()));
    }

    /// <summary>Build a canonical error object from parts, or return null when required parts are invalid.</summary>
    public static JsonObject? BuildError(JsonNode? parts, string? operationId = null)
    {
        if (parts is not JsonObject partObject)
        {
            return null;
        }

        if (!TryGetRequiredString(partObject, "code", out var code) ||
            !TryGetRequiredString(partObject, "type", out var type) ||
            !TryGetRequiredString(partObject, "message", out var message))
        {
            return null;
        }

        var result = new JsonObject
        {
            ["code"] = code,
            ["type"] = type,
            ["message"] = message,
        };

        foreach (var field in OptionalFields)
        {
            if (partObject.TryGetPropertyValue(field, out var fieldValue))
            {
                result[field] = fieldValue?.DeepClone();
            }
        }

        if (JsonNodeUtility.IsTrue(result["fatal"]))
        {
            result["escaped"] = true;
        }

        JsonNode? firstFrame = null;
        if (partObject.TryGetPropertyValue("frames", out var framesNode) &&
            framesNode is JsonArray frames &&
            frames.Count > 0)
        {
            JsonNode? selected = null;
            foreach (var frame in frames)
            {
                if (frame is JsonObject candidate && JsonNodeUtility.IsTrue(candidate["inApp"]))
                {
                    selected = candidate;
                    break;
                }
            }

            selected ??= frames[0];
            if (selected is JsonObject)
            {
                firstFrame = selected;
            }
        }

        result["fingerprint"] = Fingerprint(code, type, operationId, firstFrame);
        return result;
    }

    /// <summary>Build a canonical error object from parsed JSON parts, or return null when invalid.</summary>
    public static JsonObject? BuildError(JsonElement parts, string? operationId = null)
    {
        return BuildError(JsonNode.Parse(parts.GetRawText()), operationId);
    }

    private static bool TryGetRequiredString(JsonObject value, string field, out string text)
    {
        if (value.TryGetPropertyValue(field, out var node) &&
            JsonNodeUtility.TryGetString(node, out var candidate) &&
            candidate.Length > 0)
        {
            text = candidate;
            return true;
        }

        text = string.Empty;
        return false;
    }
}
