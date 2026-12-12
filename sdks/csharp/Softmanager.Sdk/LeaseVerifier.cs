namespace Softmanager.Sdk;

public static class LeaseVerifier
{
    public const string SchemaVersion = "1";
    public const string Issuer = "softmanager";

    public static void Verify(
        SignedLease lease,
        string publicKeyHex,
        long nowMs,
        string? expectedDeviceId = null,
        string? expectedProductCode = null)
    {
        if (lease.Claims.SchemaVersion != SchemaVersion)
            throw new SoftmanagerException(SoftmanagerError.LeaseSchema, "unsupported schema version");
        if (lease.Claims.Issuer != Issuer)
            throw new SoftmanagerException(SoftmanagerError.LeaseWrongIssuer, "issuer mismatch");
        if (lease.Encoding != "ed25519-hex")
            throw new SoftmanagerException(SoftmanagerError.LeaseEncoding, "unsupported encoding");

        if (expectedDeviceId is not null && lease.Claims.DeviceId != expectedDeviceId)
            throw new SoftmanagerException(SoftmanagerError.LeaseWrongDevice, "device mismatch");
        if (expectedProductCode is not null &&
            (lease.Claims.ProductCode != expectedProductCode || lease.Claims.Audience != expectedProductCode))
            throw new SoftmanagerException(SoftmanagerError.LeaseWrongProduct, "product mismatch");

        if (!long.TryParse(lease.Claims.NotBefore, out var notBefore)) notBefore = 0;
        if (!long.TryParse(lease.Claims.ExpiresAt, out var expires)) expires = long.MaxValue;
        if (nowMs < notBefore)
            throw new SoftmanagerException(SoftmanagerError.LeaseNotBefore, "lease not yet valid");
        if (nowMs > expires)
            throw new SoftmanagerException(SoftmanagerError.LeaseExpired, "lease expired");

        byte[] pk;
        try { pk = SoftmanagerCrypto.HexDecode(publicKeyHex); }
        catch { throw new SoftmanagerException(SoftmanagerError.LeaseUnknownKey, "invalid public key"); }
        if (pk.Length != 32)
            throw new SoftmanagerException(SoftmanagerError.LeaseUnknownKey, "public key must be 32 bytes");

        byte[] sig;
        try { sig = SoftmanagerCrypto.HexDecode(lease.Signature); }
        catch { throw new SoftmanagerException(SoftmanagerError.LeaseBadSignature, "invalid signature hex"); }
        if (sig.Length != 64)
            throw new SoftmanagerException(SoftmanagerError.LeaseBadSignature, "signature must be 64 bytes");

        var msg = CanonicalJson.SerializeObjectBytes(lease.Claims);
        if (!SoftmanagerCrypto.VerifyEd25519(pk, msg, sig))
            throw new SoftmanagerException(SoftmanagerError.LeaseBadSignature, "signature verification failed");
    }
}
