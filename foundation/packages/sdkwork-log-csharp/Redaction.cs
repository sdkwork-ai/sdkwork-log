using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

namespace Sdkwork.Log;

/// <summary>Secret-key detection and text/attribute redaction.</summary>
public static class Redaction
{
    /// <summary>The marker used in place of redacted values.</summary>
    public const string Redacted = "[REDACTED]";

    private const string JsWhitespace = @"[\t\n\v\f\r \u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000\uFEFF]";

    private static readonly string[] SensitiveMarkers =
    {
        "password",
        "passwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "api-key",
        "authorization",
        "cookie",
        "private_key",
        "access_key",
        "credential",
        "verification_code",
        "verificationcode",
        "otp",
    };

    // The reference implementation uses JavaScript's ASCII \b word boundaries.
    private static readonly Regex BearerPattern = new(
        @"(?<![A-Za-z0-9_])Bearer" + JsWhitespace + @"+[A-Za-z0-9._~+/=-]+",
        RegexOptions.IgnoreCase | RegexOptions.CultureInvariant);

    private static readonly Regex AssignmentPattern = new(
        @"(?<![A-Za-z0-9_])(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)" +
        @"(?![A-Za-z0-9_])(" + JsWhitespace + @"*[:=]" + JsWhitespace + @"*)([^\s,;]+)",
        RegexOptions.IgnoreCase | RegexOptions.CultureInvariant);

    /// <summary>Return true when <paramref name="key"/> contains a sensitive marker.</summary>
    public static bool IsSensitiveKey(string key)
    {
        ArgumentNullException.ThrowIfNull(key);
        var lower = key.ToLowerInvariant();
        foreach (var marker in SensitiveMarkers)
        {
            if (lower.Contains(marker, StringComparison.Ordinal))
            {
                return true;
            }
        }

        return false;
    }

    /// <summary>Mask bearer tokens and secret-like assignments in <paramref name="text"/>.</summary>
    public static string RedactText(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        var result = BearerPattern.Replace(text, "Bearer " + Redacted);
        return AssignmentPattern.Replace(
            result,
            match => match.Groups[1].Value + match.Groups[2].Value + Redacted);
    }

    /// <summary>Recursively copy a JSON value, redacting sensitive keys and string values.</summary>
    public static JsonNode? SanitizeAttributes(JsonNode? attributes)
    {
        switch (attributes)
        {
            case null:
                return null;
            case JsonValue value:
            {
                return value.TryGetValue<string>(out var text)
                    ? JsonValue.Create(RedactText(text))
                    : value.DeepClone();
            }
            case JsonArray array:
            {
                var result = new JsonArray();
                foreach (var item in array)
                {
                    result.Add(SanitizeAttributes(item));
                }

                return result;
            }
            case JsonObject jsonObject:
            {
                var result = new JsonObject();
                foreach (var property in jsonObject)
                {
                    result[property.Key] = IsSensitiveKey(property.Key)
                        ? JsonValue.Create(Redacted)
                        : SanitizeAttributes(property.Value);
                }

                return result;
            }
            default:
                return attributes.DeepClone();
        }
    }

    /// <summary>Recursively copy a parsed JSON value, redacting sensitive keys and string values.</summary>
    public static JsonNode? SanitizeAttributes(JsonElement attributes)
    {
        return SanitizeAttributes(JsonNode.Parse(attributes.GetRawText()));
    }
}
