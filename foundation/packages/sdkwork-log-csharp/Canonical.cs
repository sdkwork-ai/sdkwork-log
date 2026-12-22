using System.Globalization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Sdkwork.Log;

/// <summary>Compact sorted-key canonical JSON and lowercase SHA-256 helpers.</summary>
public static class Canonical
{
    /// <summary>Serialize a JSON value as compact RFC 8785-compatible canonical JSON.</summary>
    public static string CanonicalJson(JsonNode? value)
    {
        var builder = new StringBuilder();
        WriteNode(builder, value);
        return builder.ToString();
    }

    /// <summary>Serialize a parsed JSON element as compact RFC 8785-compatible canonical JSON.</summary>
    public static string CanonicalJson(JsonElement value)
    {
        var builder = new StringBuilder();
        WriteElement(builder, value);
        return builder.ToString();
    }

    /// <summary>Return the lowercase hexadecimal SHA-256 of the UTF-8 encoding of <paramref name="text"/>.</summary>
    public static string Sha256Hex(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        var hash = SHA256.HashData(Encoding.UTF8.GetBytes(text));
        return Convert.ToHexString(hash).ToLowerInvariant();
    }

    private static void WriteNode(StringBuilder builder, JsonNode? node)
    {
        if (node is null)
        {
            builder.Append("null");
            return;
        }

        switch (node)
        {
            case JsonObject jsonObject:
            {
                var properties = new List<KeyValuePair<string, JsonNode?>>(jsonObject.Count);
                foreach (var property in jsonObject)
                {
                    properties.Add(property);
                }

                properties.Sort((left, right) => string.CompareOrdinal(left.Key, right.Key));
                builder.Append('{');
                for (var index = 0; index < properties.Count; index++)
                {
                    if (index > 0)
                    {
                        builder.Append(',');
                    }

                    WriteString(builder, properties[index].Key);
                    builder.Append(':');
                    WriteNode(builder, properties[index].Value);
                }

                builder.Append('}');
                break;
            }
            case JsonArray jsonArray:
            {
                builder.Append('[');
                for (var index = 0; index < jsonArray.Count; index++)
                {
                    if (index > 0)
                    {
                        builder.Append(',');
                    }

                    WriteNode(builder, jsonArray[index]);
                }

                builder.Append(']');
                break;
            }
            case JsonValue jsonValue:
                WriteJsonValue(builder, jsonValue);
                break;
            default:
                throw new ArgumentException("canonicalJson requires JSON-compatible values.", nameof(node));
        }
    }

    private static void WriteJsonValue(StringBuilder builder, JsonValue value)
    {
        switch (value.GetValueKind())
        {
            case JsonValueKind.Null:
                builder.Append("null");
                break;
            case JsonValueKind.True:
                builder.Append("true");
                break;
            case JsonValueKind.False:
                builder.Append("false");
                break;
            case JsonValueKind.String:
                WriteString(builder, value.GetValue<string>());
                break;
            case JsonValueKind.Number:
                WriteNumber(builder, value.ToJsonString());
                break;
            default:
                throw new ArgumentException("canonicalJson requires JSON-compatible values.", nameof(value));
        }
    }

    private static void WriteElement(StringBuilder builder, JsonElement element)
    {
        switch (element.ValueKind)
        {
            case JsonValueKind.Null:
                builder.Append("null");
                break;
            case JsonValueKind.True:
                builder.Append("true");
                break;
            case JsonValueKind.False:
                builder.Append("false");
                break;
            case JsonValueKind.String:
                WriteString(builder, element.GetString() ?? string.Empty);
                break;
            case JsonValueKind.Number:
                WriteNumber(builder, element.GetRawText());
                break;
            case JsonValueKind.Array:
            {
                builder.Append('[');
                var first = true;
                foreach (var item in element.EnumerateArray())
                {
                    if (!first)
                    {
                        builder.Append(',');
                    }

                    first = false;
                    WriteElement(builder, item);
                }

                builder.Append(']');
                break;
            }
            case JsonValueKind.Object:
            {
                var properties = new List<JsonProperty>();
                foreach (var property in element.EnumerateObject())
                {
                    properties.Add(property);
                }

                properties.Sort((left, right) => string.CompareOrdinal(left.Name, right.Name));
                builder.Append('{');
                for (var index = 0; index < properties.Count; index++)
                {
                    if (index > 0)
                    {
                        builder.Append(',');
                    }

                    WriteString(builder, properties[index].Name);
                    builder.Append(':');
                    WriteElement(builder, properties[index].Value);
                }

                builder.Append('}');
                break;
            }
            default:
                throw new ArgumentException("canonicalJson requires JSON-compatible values.", nameof(element));
        }
    }

    private static void WriteString(StringBuilder builder, string value)
    {
        builder.Append('"');
        for (var index = 0; index < value.Length; index++)
        {
            var character = value[index];
            switch (character)
            {
                case '"':
                    builder.Append("\\\"");
                    break;
                case '\\':
                    builder.Append("\\\\");
                    break;
                case '\b':
                    builder.Append("\\b");
                    break;
                case '\f':
                    builder.Append("\\f");
                    break;
                case '\n':
                    builder.Append("\\n");
                    break;
                case '\r':
                    builder.Append("\\r");
                    break;
                case '\t':
                    builder.Append("\\t");
                    break;
                default:
                    if (character < 0x20)
                    {
                        AppendUnicodeEscape(builder, character);
                    }
                    else if (char.IsHighSurrogate(character) &&
                             index + 1 < value.Length &&
                             char.IsLowSurrogate(value[index + 1]))
                    {
                        builder.Append(character);
                        builder.Append(value[index + 1]);
                        index++;
                    }
                    else if (char.IsSurrogate(character))
                    {
                        // RFC 8785 operates on Unicode scalar values. Keep unpaired
                        // surrogates visible as escapes instead of emitting invalid UTF-8.
                        AppendUnicodeEscape(builder, character);
                    }
                    else
                    {
                        builder.Append(character);
                    }

                    break;
            }
        }

        builder.Append('"');
    }

    private static void AppendUnicodeEscape(StringBuilder builder, char character)
    {
        builder.Append("\\u");
        builder.Append(((int)character).ToString("x4", CultureInfo.InvariantCulture));
    }

    private static void WriteNumber(StringBuilder builder, string raw)
    {
        if (!double.TryParse(raw, NumberStyles.Float, CultureInfo.InvariantCulture, out var number) ||
            !double.IsFinite(number))
        {
            throw new ArgumentException("canonicalJson requires finite JSON numbers.");
        }

        builder.Append(FormatNumber(number));
    }

    // Formats a finite double using the ECMAScript Number::toString rules that
    // RFC 8785 requires for JSON number serialization.
    private static string FormatNumber(double value)
    {
        if (value == 0d)
        {
            return "0";
        }

        if (value < 0d)
        {
            return "-" + FormatNumber(-value);
        }

        var text = value.ToString("R", CultureInfo.InvariantCulture);
        var exponent = 0;
        var exponentIndex = text.IndexOfAny(new[] { 'e', 'E' });
        var mantissa = text;
        if (exponentIndex >= 0)
        {
            exponent = int.Parse(
                text[(exponentIndex + 1)..],
                NumberStyles.AllowLeadingSign,
                CultureInfo.InvariantCulture);
            mantissa = text[..exponentIndex];
        }

        var decimalIndex = mantissa.IndexOf('.');
        var pointPosition = decimalIndex >= 0 ? decimalIndex : mantissa.Length;
        var rawDigits = mantissa.Replace(".", string.Empty, StringComparison.Ordinal);
        var firstNonZero = 0;
        while (firstNonZero < rawDigits.Length && rawDigits[firstNonZero] == '0')
        {
            firstNonZero++;
        }

        var digits = rawDigits[firstNonZero..];
        if (digits.Length == 0)
        {
            return "0";
        }

        var scale = exponent + pointPosition - rawDigits.Length;
        var trailingZeros = 0;
        while (digits.Length - trailingZeros > 1 &&
               digits[digits.Length - trailingZeros - 1] == '0')
        {
            trailingZeros++;
        }

        if (trailingZeros > 0)
        {
            digits = digits[..^trailingZeros];
            scale += trailingZeros;
        }

        var digitCount = digits.Length;
        var point = scale + digitCount;

        if (digitCount <= point && point <= 21)
        {
            return digits + new string('0', point - digitCount);
        }

        if (point > 0 && point <= 21)
        {
            return digits[..point] + "." + digits[point..];
        }

        if (point > -6 && point <= 0)
        {
            return "0." + new string('0', -point) + digits;
        }

        var exponentValue = point - 1;
        var exponentText = (exponentValue >= 0 ? "+" : "-") +
                           Math.Abs(exponentValue).ToString(CultureInfo.InvariantCulture);
        return digitCount == 1
            ? digits + "e" + exponentText
            : digits[..1] + "." + digits[1..] + "e" + exponentText;
    }
}

internal static class JsonNodeUtility
{
    public static bool TryGetString(JsonNode? node, out string value)
    {
        if (node is JsonValue jsonValue && jsonValue.TryGetValue<string>(out var text))
        {
            value = text;
            return true;
        }

        value = string.Empty;
        return false;
    }

    public static bool IsTrue(JsonNode? node)
    {
        return node is JsonValue jsonValue &&
               jsonValue.TryGetValue<bool>(out var value) &&
               value;
    }

    public static bool TryGetNumber(JsonNode? node, out double value)
    {
        value = 0d;
        if (node is not JsonValue jsonValue)
        {
            return false;
        }

        string raw;
        try
        {
            raw = jsonValue.ToJsonString();
        }
        catch (Exception exception)
            when (exception is ArgumentException or InvalidOperationException or NotSupportedException)
        {
            return false;
        }

        if (!double.TryParse(raw, NumberStyles.Float, CultureInfo.InvariantCulture, out var number) ||
            !double.IsFinite(number))
        {
            return false;
        }

        value = number;
        return true;
    }
}
