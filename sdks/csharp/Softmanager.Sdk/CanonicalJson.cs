using System.Text;
using System.Text.Json;

namespace Softmanager.Sdk;

/// <summary>
/// Deterministic JSON serialization matching Rust <c>crypto_core::canonical_json</c>:
/// object keys sorted lexicographically; no insignificant whitespace.
/// </summary>
public static class CanonicalJson
{
    public static string Serialize(JsonElement element)
    {
        var sb = new StringBuilder();
        Write(sb, element);
        return sb.ToString();
    }

    public static byte[] SerializeBytes(JsonElement element) =>
        Encoding.UTF8.GetBytes(Serialize(element));

    public static byte[] SerializeObjectBytes<T>(T value)
    {
        using var doc = JsonDocument.Parse(JsonSerializer.Serialize(value));
        return SerializeBytes(doc.RootElement);
    }

    static void Write(StringBuilder sb, JsonElement el)
    {
        switch (el.ValueKind)
        {
            case JsonValueKind.Null:
                sb.Append("null");
                break;
            case JsonValueKind.True:
                sb.Append("true");
                break;
            case JsonValueKind.False:
                sb.Append("false");
                break;
            case JsonValueKind.Number:
                sb.Append(el.GetRawText());
                break;
            case JsonValueKind.String:
                sb.Append(JsonSerializer.Serialize(el.GetString()));
                break;
            case JsonValueKind.Array:
                sb.Append('[');
                var first = true;
                foreach (var item in el.EnumerateArray())
                {
                    if (!first) sb.Append(',');
                    first = false;
                    Write(sb, item);
                }
                sb.Append(']');
                break;
            case JsonValueKind.Object:
                var props = el.EnumerateObject().OrderBy(p => p.Name, StringComparer.Ordinal).ToList();
                sb.Append('{');
                for (var i = 0; i < props.Count; i++)
                {
                    if (i > 0) sb.Append(',');
                    sb.Append(JsonSerializer.Serialize(props[i].Name));
                    sb.Append(':');
                    Write(sb, props[i].Value);
                }
                sb.Append('}');
                break;
            default:
                throw new SoftmanagerException(SoftmanagerError.Serialize, $"unsupported JSON kind {el.ValueKind}");
        }
    }
}
