namespace Softmanager.Sdk;

public enum SoftmanagerError
{
    Config,
    Http,
    Api,
    OfflineUnavailable,
    LeaseSchema,
    LeaseUnknownKey,
    LeaseEncoding,
    LeaseBadSignature,
    LeaseNotBefore,
    LeaseExpired,
    LeaseWrongDevice,
    LeaseWrongProduct,
    LeaseWrongIssuer,
    Serialize,
    HashMismatch,
}

public sealed class SoftmanagerException : Exception
{
    public SoftmanagerError Code { get; }
    public int? StatusCode { get; }

    public SoftmanagerException(SoftmanagerError code, string message, int? statusCode = null, Exception? inner = null)
        : base(message, inner)
    {
        Code = code;
        StatusCode = statusCode;
    }
}
