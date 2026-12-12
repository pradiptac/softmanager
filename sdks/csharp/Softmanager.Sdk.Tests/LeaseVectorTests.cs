using System.Text.Json;
using Softmanager.Sdk;

namespace Softmanager.Sdk.Tests;

public class LeaseVectorTests
{
    // crypto_core::KeyPair::from_seed([0x01; 32]).public_key_hex()
    const string DevPublicKeyHex = "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c";

    static string VectorPath(string name)
    {
        var dir = Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, "..", "..", "..", "..", "..", "shared-test-vectors"));
        return Path.Combine(dir, name);
    }

    [Fact]
    public void SignedLeaseVector_Verifies_AndExposesEntitlements()
    {
        var raw = File.ReadAllText(VectorPath("signed_lease_ed25519.json"));
        var lease = JsonSerializer.Deserialize<SignedLease>(raw)!;
        LeaseVerifier.Verify(
            lease,
            DevPublicKeyHex,
            nowMs: 2000,
            expectedDeviceId: "stable-client-generated-id",
            expectedProductCode: "REMOTEDESK");

        var ents = EntitlementView.FromLease(lease);
        Assert.Contains("feature.remote_access", ents.Features);
        Assert.Equal(new[] { "stable" }, ents.AllowedChannels);
    }

    [Fact]
    public void ExpiredLease_IsRejected()
    {
        var raw = File.ReadAllText(VectorPath("signed_lease_ed25519.json"));
        var lease = JsonSerializer.Deserialize<SignedLease>(raw)!;
        var ex = Assert.Throws<SoftmanagerException>(() =>
            LeaseVerifier.Verify(lease, DevPublicKeyHex, nowMs: 9000));
        Assert.Equal(SoftmanagerError.LeaseExpired, ex.Code);
    }

    [Fact]
    public void CanonicalJson_SortsObjectKeys()
    {
        using var doc = JsonDocument.Parse("""{"b":1,"a":2}""");
        Assert.Equal("""{"a":2,"b":1}""", CanonicalJson.Serialize(doc.RootElement));
    }

    [Fact]
    public void ArtifactHash_RoundTrip()
    {
        var bytes = "softmanager-phase14"u8.ToArray();
        var hex = SoftmanagerCrypto.Sha256Hex(bytes);
        SoftmanagerCrypto.VerifyArtifactSha256(bytes, hex);
        Assert.Throws<SoftmanagerException>(() => SoftmanagerCrypto.VerifyArtifactSha256(bytes, "00"));
    }

    [Fact]
    public void OfflineValidate_UsesRegisteredKey()
    {
        var raw = File.ReadAllText(VectorPath("signed_lease_ed25519.json"));
        var lease = JsonSerializer.Deserialize<SignedLease>(raw)!;
        var store = new MemoryLeaseStore();
        store.Save(lease);
        using var client = new SoftmanagerClient(
            new SoftmanagerClientOptions { BaseUrl = "http://localhost", ProductCode = "REMOTEDESK" },
            new DeviceInfo { DeviceId = "stable-client-generated-id", FingerprintHash = "fp" },
            store);
        client.RegisterPublicKey("lease-signing-dev-1", DevPublicKeyHex);
        var ok = client.ValidateOffline(2000);
        Assert.Equal("lease-1", ok.Claims.LeaseId);
    }
}
