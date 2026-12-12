using System.Security.Cryptography;
using System.Text;
using NSec.Cryptography;

namespace Softmanager.Sdk;

public static class SoftmanagerCrypto
{
    public static byte[] HexDecode(string hex)
    {
        try
        {
            return Convert.FromHexString(hex);
        }
        catch (FormatException ex)
        {
            throw new SoftmanagerException(SoftmanagerError.LeaseEncoding, "invalid hex", inner: ex);
        }
    }

    public static string HexEncode(ReadOnlySpan<byte> bytes)
    {
        var sb = new StringBuilder(bytes.Length * 2);
        foreach (var b in bytes) sb.Append(b.ToString("x2"));
        return sb.ToString();
    }

    public static string Sha256Hex(ReadOnlySpan<byte> data)
    {
        Span<byte> hash = stackalloc byte[32];
        SHA256.HashData(data, hash);
        return HexEncode(hash);
    }

    public static bool VerifyEd25519(ReadOnlySpan<byte> publicKey, ReadOnlySpan<byte> message, ReadOnlySpan<byte> signature)
    {
        if (publicKey.Length != 32 || signature.Length != 64) return false;
        var algo = SignatureAlgorithm.Ed25519;
        var pk = PublicKey.Import(algo, publicKey, KeyBlobFormat.RawPublicKey);
        return algo.Verify(pk, message, signature);
    }

    public static void VerifyArtifactSha256(ReadOnlySpan<byte> bytes, string expectedHex)
    {
        var got = Sha256Hex(bytes);
        if (!got.Equals(expectedHex, StringComparison.OrdinalIgnoreCase))
            throw new SoftmanagerException(SoftmanagerError.HashMismatch, $"artifact sha256 mismatch: got {got}");
    }
}
