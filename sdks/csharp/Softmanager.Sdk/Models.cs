using System.Text.Json.Serialization;

namespace Softmanager.Sdk;

public sealed class DeviceInfo
{
    [JsonPropertyName("device_id")]
    public string DeviceId { get; set; } = "";

    [JsonPropertyName("fingerprint_hash")]
    public string FingerprintHash { get; set; } = "";

    [JsonPropertyName("name")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Name { get; set; }

    [JsonPropertyName("os")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Os { get; set; }

    [JsonPropertyName("architecture")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Architecture { get; set; }
}

public sealed class LeaseClaims
{
    [JsonPropertyName("schema_version")]
    public string SchemaVersion { get; set; } = "1";

    [JsonPropertyName("issuer")]
    public string Issuer { get; set; } = "softmanager";

    [JsonPropertyName("audience")]
    public string Audience { get; set; } = "";

    [JsonPropertyName("lease_id")]
    public string LeaseId { get; set; } = "";

    [JsonPropertyName("license_id")]
    public string LicenseId { get; set; } = "";

    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("product_code")]
    public string ProductCode { get; set; } = "";

    [JsonPropertyName("device_id")]
    public string DeviceId { get; set; } = "";

    [JsonPropertyName("issued_at")]
    public string IssuedAt { get; set; } = "";

    [JsonPropertyName("not_before")]
    public string NotBefore { get; set; } = "";

    [JsonPropertyName("expires_at")]
    public string ExpiresAt { get; set; } = "";

    [JsonPropertyName("features")]
    public List<string> Features { get; set; } = new();

    [JsonPropertyName("updates_until")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? UpdatesUntil { get; set; }

    [JsonPropertyName("allowed_channels")]
    public List<string> AllowedChannels { get; set; } = new();

    [JsonPropertyName("signing_key_id")]
    public string SigningKeyId { get; set; } = "";
}

public sealed class SignedLease
{
    [JsonPropertyName("claims")]
    public LeaseClaims Claims { get; set; } = new();

    [JsonPropertyName("signature")]
    public string Signature { get; set; } = "";

    [JsonPropertyName("encoding")]
    public string Encoding { get; set; } = "ed25519-hex";
}

public sealed class ActivateLicenseRequest
{
    [JsonPropertyName("product_code")]
    public string ProductCode { get; set; } = "";

    [JsonPropertyName("license_key")]
    public string LicenseKey { get; set; } = "";

    [JsonPropertyName("device")]
    public DeviceInfo Device { get; set; } = new();

    [JsonPropertyName("email")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Email { get; set; }

    [JsonPropertyName("application_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? ApplicationVersion { get; set; }

    [JsonPropertyName("sdk_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? SdkVersion { get; set; }
}

public sealed class ActivateLicenseResponse
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("license_id")]
    public string LicenseId { get; set; } = "";

    [JsonPropertyName("product_code")]
    public string ProductCode { get; set; } = "";

    [JsonPropertyName("status")]
    public string Status { get; set; } = "";

    [JsonPropertyName("lease")]
    public SignedLease Lease { get; set; } = new();

    [JsonPropertyName("server_time")]
    public string ServerTime { get; set; } = "";

    [JsonPropertyName("next_validation_after")]
    public string? NextValidationAfter { get; set; }
}

public sealed class ValidateLicenseRequest
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("lease_id")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? LeaseId { get; set; }

    [JsonPropertyName("application_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? ApplicationVersion { get; set; }

    [JsonPropertyName("sdk_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? SdkVersion { get; set; }
}

public sealed class ValidateLicenseResponse
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("status")]
    public string Status { get; set; } = "";

    [JsonPropertyName("lease")]
    public SignedLease Lease { get; set; } = new();

    [JsonPropertyName("server_time")]
    public string ServerTime { get; set; } = "";

    [JsonPropertyName("next_validation_after")]
    public string? NextValidationAfter { get; set; }
}

public sealed class DeactivateLicenseRequest
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("reason")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Reason { get; set; }
}

public sealed class DeactivateLicenseResponse
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("status")]
    public string Status { get; set; } = "";

    [JsonPropertyName("already_deactivated")]
    public bool AlreadyDeactivated { get; set; }
}

public sealed class UpdateCheckRequest
{
    [JsonPropertyName("product_code")]
    public string ProductCode { get; set; } = "";

    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("current_version")]
    public string CurrentVersion { get; set; } = "";

    [JsonPropertyName("platform")]
    public string Platform { get; set; } = "";

    [JsonPropertyName("architecture")]
    public string Architecture { get; set; } = "";

    [JsonPropertyName("channel")]
    public string Channel { get; set; } = "stable";

    [JsonPropertyName("installed_artifact_hash")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? InstalledArtifactHash { get; set; }

    [JsonPropertyName("sdk_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? SdkVersion { get; set; }
}

public sealed class UpdateManifestRef
{
    [JsonPropertyName("object_key")]
    public string ObjectKey { get; set; } = "";

    [JsonPropertyName("sha256")]
    public string Sha256 { get; set; } = "";

    [JsonPropertyName("signature")]
    public string Signature { get; set; } = "";

    [JsonPropertyName("signing_key_id")]
    public string SigningKeyId { get; set; } = "";
}

public sealed class UpdateCheckResponse
{
    [JsonPropertyName("update_available")]
    public bool UpdateAvailable { get; set; }

    [JsonPropertyName("target_version")]
    public string? TargetVersion { get; set; }

    [JsonPropertyName("update_type")]
    public string? UpdateType { get; set; }

    [JsonPropertyName("release_id")]
    public string? ReleaseId { get; set; }

    [JsonPropertyName("manifest")]
    public UpdateManifestRef? Manifest { get; set; }

    [JsonPropertyName("patch_from_version")]
    public string? PatchFromVersion { get; set; }

    [JsonPropertyName("mandatory")]
    public bool? Mandatory { get; set; }

    [JsonPropertyName("minimum_supported_version")]
    public string? MinimumSupportedVersion { get; set; }

    [JsonPropertyName("server_time")]
    public string ServerTime { get; set; } = "";
}

public sealed class UpdateResultRequest
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("release_id")]
    public string ReleaseId { get; set; } = "";

    [JsonPropertyName("result")]
    public string Result { get; set; } = "";

    [JsonPropertyName("from_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? FromVersion { get; set; }

    [JsonPropertyName("to_version")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? ToVersion { get; set; }

    [JsonPropertyName("error_code")]
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? ErrorCode { get; set; }
}

public sealed class UpdateResultResponse
{
    [JsonPropertyName("accepted")]
    public bool Accepted { get; set; }
}

public sealed class DownloadAuthorizeRequest
{
    [JsonPropertyName("activation_id")]
    public string ActivationId { get; set; } = "";

    [JsonPropertyName("release_file_id")]
    public string ReleaseFileId { get; set; } = "";
}

public sealed class DownloadAuthorizeResponse
{
    [JsonPropertyName("release_file_id")]
    public string ReleaseFileId { get; set; } = "";

    [JsonPropertyName("download_url")]
    public string DownloadUrl { get; set; } = "";

    [JsonPropertyName("expires_at")]
    public string ExpiresAt { get; set; } = "";

    [JsonPropertyName("sha256")]
    public string Sha256 { get; set; } = "";

    [JsonPropertyName("file_name")]
    public string? FileName { get; set; }
}

public sealed class EntitlementView
{
    public IReadOnlyList<string> Features { get; init; } = Array.Empty<string>();
    public string? UpdatesUntil { get; init; }
    public IReadOnlyList<string> AllowedChannels { get; init; } = Array.Empty<string>();

    public static EntitlementView FromLease(SignedLease lease) => new()
    {
        Features = lease.Claims.Features.ToList(),
        UpdatesUntil = lease.Claims.UpdatesUntil,
        AllowedChannels = lease.Claims.AllowedChannels.ToList(),
    };
}
