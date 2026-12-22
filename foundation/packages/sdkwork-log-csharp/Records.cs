using System.Text.Json;
using System.Text.Json.Nodes;

namespace Sdkwork.Log;

/// <summary>Canonical record validation and JSONL serialization.</summary>
public static class Records
{
    private static readonly string[] BaseFields =
    {
        "timestamp",
        "level",
        "message",
        "service",
        "serviceVersion",
        "environment",
        "instance",
        "logger",
    };

    private static readonly string[] Levels = { "ERROR", "WARN", "INFO", "DEBUG", "TRACE" };

    /// <summary>Return ordered canonical-record violation codes; an empty array means valid.</summary>
    public static string[] ValidateRecord(JsonNode? record)
    {
        var value = record as JsonObject;
        var violations = new List<string>();

        foreach (var field in BaseFields)
        {
            if (value is null ||
                !value.TryGetPropertyValue(field, out var node) ||
                !JsonNodeUtility.TryGetString(node, out var text) ||
                text.Length == 0)
            {
                violations.Add("missing:" + field);
            }
        }

        string? level = null;
        if (value is not null &&
            value.TryGetPropertyValue("level", out var levelNode) &&
            JsonNodeUtility.TryGetString(levelNode, out var levelText) &&
            levelText.Length > 0)
        {
            level = levelText;
        }

        if (level is not null && Array.IndexOf(Levels, level) < 0)
        {
            violations.Add("invalid:level");
        }

        if (value is not null &&
            value.TryGetPropertyValue("schemaVersion", out var schemaNode) &&
            schemaNode is not null &&
            (!JsonNodeUtility.TryGetString(schemaNode, out var schemaVersion) ||
             schemaVersion != "sdkwork.log.v1"))
        {
            violations.Add("invalid:schemaVersion");
        }

        if (level is "WARN" or "ERROR" &&
            (value is null ||
             !value.TryGetPropertyValue("event", out var eventNode) ||
             !JsonNodeUtility.TryGetString(eventNode, out var eventText) ||
             eventText.Length == 0))
        {
            violations.Add("missing:event");
        }

        if (level == "ERROR" && value is not null)
        {
            if (!value.TryGetPropertyValue("traceId", out var traceNode) ||
                !JsonNodeUtility.TryGetString(traceNode, out var traceId) ||
                traceId.Length == 0)
            {
                violations.Add("missing:traceId");
            }

            if (!value.TryGetPropertyValue("error", out var errorNode) || errorNode is not JsonObject error)
            {
                violations.Add("missing:error");
            }
            else
            {
                foreach (var field in new[] { "code", "type", "message" })
                {
                    if (!error.TryGetPropertyValue(field, out var fieldNode) ||
                        !JsonNodeUtility.TryGetString(fieldNode, out var fieldText) ||
                        fieldText.Length == 0)
                    {
                        violations.Add("missing:error." + field);
                    }
                }

                var stackValid =
                    error.TryGetPropertyValue("stack", out var stackNode) &&
                    JsonNodeUtility.TryGetString(stackNode, out var stack) &&
                    stack.Length > 0;
                if (!stackValid)
                {
                    stackValid =
                        error.TryGetPropertyValue("stackState", out var stateNode) &&
                        JsonNodeUtility.TryGetString(stateNode, out var state) &&
                        state == "unavailable" &&
                        error.TryGetPropertyValue("stackReason", out var reasonNode) &&
                        JsonNodeUtility.TryGetString(reasonNode, out var reason) &&
                        reason.Length > 0;
                }

                if (!stackValid)
                {
                    violations.Add("missing:error.stack");
                }

                if (error.TryGetPropertyValue("fatal", out var fatalNode) &&
                    JsonNodeUtility.IsTrue(fatalNode) &&
                    !(error.TryGetPropertyValue("escaped", out var escapedNode) &&
                      JsonNodeUtility.IsTrue(escapedNode)))
                {
                    violations.Add("invalid:error.fatal");
                }
            }
        }

        return violations.ToArray();
    }

    /// <summary>Return ordered canonical-record violation codes for a parsed JSON record.</summary>
    public static string[] ValidateRecord(JsonElement record)
    {
        return ValidateRecord(JsonNode.Parse(record.GetRawText()));
    }

    /// <summary>Return one canonical JSONL record terminated by a single LF.</summary>
    public static string SerializeRecord(JsonNode? record)
    {
        return Canonical.CanonicalJson(record) + "\n";
    }

    /// <summary>Return one canonical JSONL record for a parsed JSON record.</summary>
    public static string SerializeRecord(JsonElement record)
    {
        return SerializeRecord(JsonNode.Parse(record.GetRawText()));
    }
}
