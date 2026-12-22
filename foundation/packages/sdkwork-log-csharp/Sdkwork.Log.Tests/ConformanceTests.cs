using System.Runtime.CompilerServices;
using System.Text.Json.Nodes;
using Sdkwork.Log;
using Xunit;

namespace Sdkwork.Log.Tests;

public class ConformanceTests
{
    private static readonly JsonObject fixtures = LoadFixtures();

    private static JsonObject LoadFixtures()
    {
        foreach (var start in new[] { Directory.GetCurrentDirectory(), AppContext.BaseDirectory })
        {
            var directory = new DirectoryInfo(start);
            while (directory is not null)
            {
                var candidate = Path.Combine(directory.FullName, "specs", "conformance", "fixtures.json");
                if (File.Exists(candidate))
                {
                    return JsonNode.Parse(File.ReadAllText(candidate)).AsObject();
                }
                directory = directory.Parent;
            }
        }
        throw new FileNotFoundException("Shared conformance fixtures were not found.");
    }

    private static string Describe(JsonNode node)
    {
        return node is null ? "null" : node.ToJsonString();
    }

    private static void AssertJsonDeepEquals(JsonNode expected, JsonNode actual)
    {
        Assert.True(
            JsonNode.DeepEquals(expected, actual),
            $"Expected: {Describe(expected)}\nActual: {Describe(actual)}");
    }

    private static JsonArray ToJsonArray(IEnumerable<string> values)
    {
        var array = new JsonArray();
        foreach (var value in values)
        {
            array.Add(JsonValue.Create(value));
        }

        return array;
    }

    private static string OptionalString(JsonNode node)
    {
        return node is null ? null : node.GetValue<string>();
    }

    [Fact]
    public void Redaction_is_sensitive_key_matches_fixtures()
    {
        foreach (var fixture in fixtures["redaction"]["is_sensitive_key"].AsArray())
        {
            var key = fixture["args"]["key"].GetValue<string>();
            var expected = fixture["output"].GetValue<bool>();
            Assert.Equal(expected, Redaction.IsSensitiveKey(key));
        }
    }

    [Fact]
    public void Redaction_redact_text_matches_fixtures()
    {
        foreach (var fixture in fixtures["redaction"]["redact_text"].AsArray())
        {
            var text = fixture["args"]["text"].GetValue<string>();
            var expected = fixture["output"].GetValue<string>();
            Assert.Equal(expected, Redaction.RedactText(text));
        }
    }

    [Fact]
    public void Redaction_sanitize_attributes_matches_fixtures()
    {
        foreach (var fixture in fixtures["redaction"]["sanitize_attributes"].AsArray())
        {
            var attributes = fixture["args"]["attributes"];
            var expected = fixture["output"];
            var actual = Redaction.SanitizeAttributes(attributes);
            AssertJsonDeepEquals(expected, actual);
        }
    }

    [Fact]
    public void Canonical_canonical_json_matches_fixtures()
    {
        foreach (var fixture in fixtures["canonical"]["canonical_json"].AsArray())
        {
            var value = fixture["args"]["value"];
            var expected = fixture["output"].GetValue<string>();
            Assert.Equal(expected, Canonical.CanonicalJson(value));
        }
    }

    [Fact]
    public void Canonical_sha256_hex_matches_fixtures()
    {
        foreach (var fixture in fixtures["canonical"]["sha256_hex"].AsArray())
        {
            var text = fixture["args"]["text"].GetValue<string>();
            var expected = fixture["output"].GetValue<string>();
            Assert.Equal(expected, Canonical.Sha256Hex(text));
        }
    }

    [Fact]
    public void Error_fingerprint_matches_fixtures()
    {
        foreach (var fixture in fixtures["error"]["fingerprint"].AsArray())
        {
            var args = fixture["args"];
            var code = args["code"].GetValue<string>();
            var type = args["type"].GetValue<string>();
            var operationId = OptionalString(args["operation_id"]);
            var firstFrame = args["first_frame"];
            var expected = fixture["output"].GetValue<string>();
            Assert.Equal(expected, Errors.Fingerprint(code, type, operationId, firstFrame));
        }
    }

    [Fact]
    public void Error_build_error_matches_fixtures()
    {
        foreach (var fixture in fixtures["error"]["build_error"].AsArray())
        {
            var args = fixture["args"];
            var operationId = OptionalString(args["operation_id"]);
            var actual = Errors.BuildError(args["parts"], operationId);
            AssertJsonDeepEquals(fixture["output"], actual);
        }
    }

    [Fact]
    public void Record_validate_record_matches_fixtures()
    {
        foreach (var fixture in fixtures["record"]["validate_record"].AsArray())
        {
            var actual = Records.ValidateRecord(fixture["args"]["record"]);
            AssertJsonDeepEquals(fixture["output"], ToJsonArray(actual));
        }
    }

    [Fact]
    public void Record_serialize_record_matches_fixtures()
    {
        foreach (var fixture in fixtures["record"]["serialize_record"].AsArray())
        {
            var expected = fixture["output"].GetValue<string>();
            var actual = Records.SerializeRecord(fixture["args"]["record"]);
            Assert.Equal(expected, actual);
        }
    }

    [Fact]
    public void Context_pack_finalize_context_pack_matches_fixtures()
    {
        foreach (var fixture in fixtures["context_pack"]["finalize_context_pack"].AsArray())
        {
            var actual = ContextPacks.FinalizeContextPack(fixture["args"]["pack"]);
            AssertJsonDeepEquals(fixture["output"], actual);
        }
    }

    [Fact]
    public void Context_pack_verify_content_hash_matches_fixtures()
    {
        foreach (var fixture in fixtures["context_pack"]["verify_content_hash"].AsArray())
        {
            var expected = fixture["output"].GetValue<bool>();
            var actual = ContextPacks.VerifyContentHash(fixture["args"]["pack"]);
            Assert.Equal(expected, actual);
        }
    }

    [Fact]
    public void Context_pack_validate_context_pack_matches_fixtures()
    {
        foreach (var fixture in fixtures["context_pack"]["validate_context_pack"].AsArray())
        {
            var actual = ContextPacks.ValidateContextPack(fixture["args"]["pack"]);
            AssertJsonDeepEquals(fixture["output"], ToJsonArray(actual));
        }
    }

    [Fact]
    public void Canonical_json_formats_numbers_like_ecmascript()
    {
        var value = JsonNode.Parse(
            "{\"z\":1.0,\"a\":-0,\"m\":[1e21,1e-7,0.000001,1.5e-10,100]}");
        Assert.Equal(
            "{\"a\":0,\"m\":[1e+21,1e-7,0.000001,1.5e-10,100],\"z\":1}",
            Canonical.CanonicalJson(value));
    }

    [Fact]
    public void Canonical_json_sorts_keys_by_utf16_code_unit()
    {
        var value = JsonNode.Parse("{\"😀\":1,\"é\":2,\"a\":3,\"A\":4}");
        Assert.Equal("{\"A\":4,\"a\":3,\"é\":2,\"😀\":1}", Canonical.CanonicalJson(value));
    }

    [Fact]
    public void Finalize_context_pack_does_not_mutate_input()
    {
        var pack = JsonNode.Parse(
            "{\"generatedAt\":\"t\",\"schemaVersion\":\"sdkwork.log-context.v1\"," +
            "\"contentHash\":\"sha256:old\",\"nested\":{\"a\":1}}").AsObject();
        var before = Canonical.CanonicalJson(pack);

        var finalized = ContextPacks.FinalizeContextPack(pack);

        Assert.Equal(before, Canonical.CanonicalJson(pack));
        Assert.True(ContextPacks.VerifyContentHash(finalized));
        Assert.Equal("sha256:old", pack["contentHash"].GetValue<string>());
        Assert.NotEqual("sha256:old", finalized["contentHash"].GetValue<string>());
    }

    [Fact]
    public void Validate_record_orders_violations_per_contract()
    {
        var record = JsonNode.Parse("{\"level\":\"ERROR\",\"schemaVersion\":\"sdkwork.log.v2\"}");
        var violations = Records.ValidateRecord(record);
        var expected = JsonNode.Parse(
            "[\"missing:timestamp\",\"missing:message\",\"missing:service\"," +
            "\"missing:serviceVersion\",\"missing:environment\",\"missing:instance\"," +
            "\"missing:logger\",\"invalid:schemaVersion\",\"missing:event\"," +
            "\"missing:traceId\",\"missing:error\"]");
        AssertJsonDeepEquals(expected, ToJsonArray(violations));
    }
}
