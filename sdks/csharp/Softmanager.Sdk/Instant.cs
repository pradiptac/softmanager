namespace Softmanager.Sdk;

/// <summary>Parse lease / server instants: epoch millis or RFC3339 / ISO-8601.</summary>
public static class Instant
{
    public static long? ParseMs(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw)) return null;
        var s = raw.Trim();
        if (long.TryParse(s, out var n)) return n;
        if (DateTimeOffset.TryParse(
                s,
                System.Globalization.CultureInfo.InvariantCulture,
                System.Globalization.DateTimeStyles.AssumeUniversal |
                System.Globalization.DateTimeStyles.AdjustToUniversal,
                out var dto))
        {
            return dto.ToUnixTimeMilliseconds();
        }
        return null;
    }
}
