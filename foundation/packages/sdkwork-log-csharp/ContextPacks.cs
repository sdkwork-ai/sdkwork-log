using System.Text.Json;
using System.Text.Json.Nodes;

namespace Sdkwork.Log;

/// <summary>Diagnostic context-pack content hashing and validation.</summary>
public static class ContextPacks
{
    private static readonly string[] RequiredFields =
    {
        "schemaVersion",
        "generatedAt",
        "profile",
        "budget",
        "traceId",
        "incident",
        "serviceContext",
        "correlation",
        "evidence",
        "redaction",
        "provenance",
        "contentHash",
    };

    private static readonly HashSet<string> Profiles =
        new(StringComparer.Ordinal) { "compact", "standard", "deep", "custom" };

    /// <summary>Return a new pack with contentHash set, ignoring contentHash and generatedAt in the hash.</summary>
    public static JsonObject FinalizeContextPack(JsonNode? pack)
    {
        if (pack is not JsonObject packObject)
        {
            throw new ArgumentException("Context pack must be a JSON object.", nameof(pack));
        }

        var contentHash = ComputeHash(packObject);
        var result = new JsonObject();
        foreach (var property in packObject)
        {
            result[property.Key] = property.Value?.DeepClone();
        }

        result["contentHash"] = contentHash;
        return result;
    }

    /// <summary>Return a new pack with contentHash set for a parsed JSON pack.</summary>
    public static JsonObject FinalizeContextPack(JsonElement pack)
    {
        return FinalizeContextPack(JsonNode.Parse(pack.GetRawText()));
    }

    /// <summary>Return true only when contentHash matches the canonical pack content.</summary>
    public static bool VerifyContentHash(JsonNode? pack)
    {
        if (pack is not JsonObject packObject)
        {
            return false;
        }

        if (!packObject.TryGetPropertyValue("contentHash", out var contentHashNode) ||
            !JsonNodeUtility.TryGetString(contentHashNode, out var contentHash))
        {
            return false;
        }

        return string.Equals(contentHash, ComputeHash(packObject), StringComparison.Ordinal);
    }

    /// <summary>Return true only when a parsed JSON pack has a matching contentHash.</summary>
    public static bool VerifyContentHash(JsonElement pack)
    {
        return VerifyContentHash(JsonNode.Parse(pack.GetRawText()));
    }

    /// <summary>Return ordered context-pack violation codes; an empty array means valid.</summary>
    public static string[] ValidateContextPack(JsonNode? pack)
    {
        var value = pack as JsonObject;
        var violations = new List<string>();

        foreach (var field in RequiredFields)
        {
            if (value is null ||
                !value.TryGetPropertyValue(field, out var fieldValue) ||
                fieldValue is null)
            {
                violations.Add("missing:" + field);
            }
        }

        if (value is null)
        {
            return violations.ToArray();
        }

        if (value.TryGetPropertyValue("schemaVersion", out var schemaNode) &&
            schemaNode is not null &&
            (!JsonNodeUtility.TryGetString(schemaNode, out var schemaVersion) ||
             schemaVersion != "sdkwork.log-context.v1"))
        {
            violations.Add("invalid:schemaVersion");
        }

        if (value.TryGetPropertyValue("profile", out var profileNode) &&
            profileNode is not null &&
            (!JsonNodeUtility.TryGetString(profileNode, out var profile) ||
             !Profiles.Contains(profile)))
        {
            violations.Add("invalid:profile");
        }

        if (value.TryGetPropertyValue("redaction", out var redactionNode) &&
            redactionNode is not null &&
            (redactionNode is not JsonObject redaction ||
             !JsonNodeUtility.IsTrue(redaction["applied"])))
        {
            violations.Add("invalid:redaction.applied");
        }

        if (value.TryGetPropertyValue("provenance", out var provenanceNode) &&
            provenanceNode is not null &&
            (provenanceNode is not JsonObject provenance ||
             !provenance.TryGetPropertyValue("contentTrust", out var trustNode) ||
             !JsonNodeUtility.TryGetString(trustNode, out var trust) ||
             trust != "untrusted-data"))
        {
            violations.Add("invalid:provenance.contentTrust");
        }

        if (value.TryGetPropertyValue("budget", out var budgetNode) &&
            budgetNode is not null &&
            (budgetNode is not JsonObject budget ||
             !budget.TryGetPropertyValue("maxTokens", out var maxNode) ||
             !budget.TryGetPropertyValue("estimatedTokens", out var estimatedNode) ||
             !JsonNodeUtility.TryGetNumber(maxNode, out var maxTokens) ||
             !JsonNodeUtility.TryGetNumber(estimatedNode, out var estimatedTokens) ||
             estimatedTokens > maxTokens))
        {
            violations.Add("invalid:budget");
        }

        if (value.TryGetPropertyValue("contentHash", out var contentHashNode) &&
            contentHashNode is not null &&
            !VerifyContentHash(value))
        {
            violations.Add("invalid:contentHash");
        }

        return violations.ToArray();
    }

    /// <summary>Return ordered context-pack violation codes for a parsed JSON pack.</summary>
    public static string[] ValidateContextPack(JsonElement pack)
    {
        return ValidateContextPack(JsonNode.Parse(pack.GetRawText()));
    }

    private static string ComputeHash(JsonObject pack)
    {
        var content = new JsonObject();
        foreach (var property in pack)
        {
            if (property.Key == "contentHash" || property.Key == "generatedAt")
            {
                continue;
            }

            content[property.Key] = property.Value?.DeepClone();
        }

        return "sha256:" + Canonical.Sha256Hex(Canonical.CanonicalJson(content));
    }
}
