using System.Net;
using System.Net.Http.Json;
using System.Text.Json;

namespace Softmanager.Sdk;

public sealed class SoftmanagerClientOptions
{
    public required string BaseUrl { get; init; }
    public required string ProductCode { get; init; }
    public TimeSpan Timeout { get; init; } = TimeSpan.FromSeconds(15);
    public long OfflineGraceMs { get; init; }
}

public sealed class SoftmanagerClient : IDisposable
{
    const int MaxRetries = 4;
    const long OfflineClockSkewMs = 60_000;
    const string SdkVersion = "0.1.0";

    readonly SoftmanagerClientOptions _options;
    readonly HttpClient _http;
    readonly DeviceInfo _device;
    readonly ILeaseStore _store;
    readonly Dictionary<string, string> _publicKeys = new(StringComparer.Ordinal);
    readonly bool _ownsHttp;

    public SoftmanagerClient(
        SoftmanagerClientOptions options,
        DeviceInfo device,
        ILeaseStore store,
        HttpClient? httpClient = null)
    {
        _options = options;
        _device = device;
        _store = store;
        if (httpClient is null)
        {
            _http = new HttpClient { Timeout = options.Timeout };
            _ownsHttp = true;
        }
        else
        {
            _http = httpClient;
            _ownsHttp = false;
        }
    }

    public void Dispose()
    {
        if (_ownsHttp) _http.Dispose();
    }

    public SignedLease? CachedLease() => _store.Load();

    public async Task RefreshPublicKeysAsync(CancellationToken ct = default)
    {
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/keys/lease";
        using var resp = await SendWithRetryAsync(() => new HttpRequestMessage(HttpMethod.Get, url), ct).ConfigureAwait(false);
        var json = await resp.Content.ReadAsStringAsync(ct).ConfigureAwait(false);
        using var doc = JsonDocument.Parse(json);
        _publicKeys.Clear();
        foreach (var item in doc.RootElement.GetProperty("items").EnumerateArray())
        {
            var status = item.GetProperty("status").GetString() ?? "";
            if (status is "active" or "retired")
            {
                var id = item.GetProperty("key_id").GetString() ?? "";
                var pk = item.GetProperty("public_key").GetString() ?? "";
                _publicKeys[id] = pk;
            }
        }
    }

    public void RegisterPublicKey(string keyId, string publicKeyHex) =>
        _publicKeys[keyId] = publicKeyHex;

    public async Task<ActivateLicenseResponse> ActivateAsync(
        string licenseKey,
        string email,
        CancellationToken ct = default)
    {
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/licenses/activate";
        var body = new ActivateLicenseRequest
        {
            ProductCode = _options.ProductCode,
            LicenseKey = licenseKey,
            Device = _device,
            Email = string.IsNullOrWhiteSpace(email) ? null : email.Trim().ToLowerInvariant(),
            SdkVersion = SdkVersion,
        };
        var res = await PostJsonAsync<ActivateLicenseResponse>(url, body, ct).ConfigureAwait(false);
        _store.Save(res.Lease);
        return res;
    }

    public async Task<ValidateLicenseResponse> ValidateOnlineAsync(CancellationToken ct = default)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/licenses/validate";
        var body = new ValidateLicenseRequest
        {
            ActivationId = lease.Claims.ActivationId,
            LeaseId = lease.Claims.LeaseId,
            SdkVersion = SdkVersion,
        };
        var res = await PostJsonAsync<ValidateLicenseResponse>(url, body, ct).ConfigureAwait(false);
        _store.Save(res.Lease);
        return res;
    }

    public async Task<DeactivateLicenseResponse> DeactivateAsync(CancellationToken ct = default)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/licenses/deactivate";
        var body = new DeactivateLicenseRequest
        {
            ActivationId = lease.Claims.ActivationId,
            Reason = "client",
        };
        var res = await PostJsonAsync<DeactivateLicenseResponse>(url, body, ct).ConfigureAwait(false);
        _store.Clear();
        return res;
    }

    public SignedLease ValidateOffline(long nowMs)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        if (!_publicKeys.TryGetValue(lease.Claims.SigningKeyId, out var pk))
            throw new SoftmanagerException(SoftmanagerError.Config, $"unknown signing key {lease.Claims.SigningKeyId}");

        if (!long.TryParse(lease.Claims.NotBefore, out var notBefore)) notBefore = 0;
        if (!long.TryParse(lease.Claims.ExpiresAt, out var expires)) expires = long.MaxValue;
        if (nowMs + OfflineClockSkewMs < notBefore)
            throw new SoftmanagerException(SoftmanagerError.LeaseNotBefore, "lease not yet valid");
        if (nowMs > expires + _options.OfflineGraceMs)
            throw new SoftmanagerException(SoftmanagerError.LeaseExpired, "lease expired");

        var probe = Math.Clamp(nowMs, notBefore, expires);
        LeaseVerifier.Verify(lease, pk, probe, _device.DeviceId, _options.ProductCode);
        return lease;
    }

    public async Task<UpdateCheckResponse> CheckUpdateAsync(
        string currentVersion,
        string platform,
        string architecture,
        string channel = "stable",
        string? installedArtifactHash = null,
        CancellationToken ct = default)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/updates/check";
        var body = new UpdateCheckRequest
        {
            ProductCode = _options.ProductCode,
            ActivationId = lease.Claims.ActivationId,
            CurrentVersion = currentVersion,
            Platform = platform,
            Architecture = architecture,
            Channel = channel,
            InstalledArtifactHash = installedArtifactHash,
            SdkVersion = SdkVersion,
        };
        var res = await PostJsonAsync<UpdateCheckResponse>(url, body, ct).ConfigureAwait(false);
        // When Mandatory is true, the client must apply the update (do not skip).
        return res;
    }

    public async Task<UpdateResultResponse> ReportUpdateResultAsync(
        string releaseId,
        string result,
        string? fromVersion = null,
        string? toVersion = null,
        string? errorCode = null,
        CancellationToken ct = default)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/client/update-result";
        var body = new UpdateResultRequest
        {
            ActivationId = lease.Claims.ActivationId,
            ReleaseId = releaseId,
            Result = result,
            FromVersion = fromVersion,
            ToVersion = toVersion,
            ErrorCode = errorCode,
        };
        return await PostJsonAsync<UpdateResultResponse>(url, body, ct).ConfigureAwait(false);
    }

    public async Task<DownloadAuthorizeResponse> AuthorizeDownloadAsync(string releaseFileId, CancellationToken ct = default)
    {
        var lease = _store.Load() ?? throw new SoftmanagerException(SoftmanagerError.OfflineUnavailable, "no cached lease");
        var url = $"{_options.BaseUrl.TrimEnd('/')}/api/v1/updates/download-authorize";
        var body = new DownloadAuthorizeRequest
        {
            ActivationId = lease.Claims.ActivationId,
            ReleaseFileId = releaseFileId,
        };
        return await PostJsonAsync<DownloadAuthorizeResponse>(url, body, ct).ConfigureAwait(false);
    }

    async Task<T> PostJsonAsync<T>(string url, object body, CancellationToken ct)
    {
        using var resp = await SendWithRetryAsync(() =>
        {
            var req = new HttpRequestMessage(HttpMethod.Post, url)
            {
                Content = JsonContent.Create(body),
            };
            return req;
        }, ct).ConfigureAwait(false);
        var text = await resp.Content.ReadAsStringAsync(ct).ConfigureAwait(false);
        try
        {
            return JsonSerializer.Deserialize<T>(text)
                   ?? throw new SoftmanagerException(SoftmanagerError.Api, "empty response", (int)resp.StatusCode);
        }
        catch (JsonException ex)
        {
            throw new SoftmanagerException(SoftmanagerError.Api, $"decode: {ex.Message}; body={text}", (int)resp.StatusCode, ex);
        }
    }

    async Task<HttpResponseMessage> SendWithRetryAsync(Func<HttpRequestMessage> factory, CancellationToken ct)
    {
        var attempt = 0;
        while (true)
        {
            try
            {
                using var req = factory();
                var resp = await _http.SendAsync(req, ct).ConfigureAwait(false);
                if (resp.IsSuccessStatusCode) return resp;
                var status = (int)resp.StatusCode;
                var text = await resp.Content.ReadAsStringAsync(ct).ConfigureAwait(false);
                if (status == 429 || (int)resp.StatusCode >= 500)
                {
                    resp.Dispose();
                    attempt++;
                    if (attempt > MaxRetries)
                        throw new SoftmanagerException(SoftmanagerError.Http, "retries exhausted");
                    await Task.Delay(Backoff(attempt), ct).ConfigureAwait(false);
                    continue;
                }
                resp.Dispose();
                throw new SoftmanagerException(SoftmanagerError.Api, text, status);
            }
            catch (SoftmanagerException) { throw; }
            catch (TaskCanceledException) when (!ct.IsCancellationRequested)
            {
                attempt++;
                if (attempt > MaxRetries)
                    throw new SoftmanagerException(SoftmanagerError.Http, "retries exhausted");
                await Task.Delay(Backoff(attempt), ct).ConfigureAwait(false);
            }
            catch (HttpRequestException ex)
            {
                attempt++;
                if (attempt > MaxRetries)
                    throw new SoftmanagerException(SoftmanagerError.Http, ex.Message, inner: ex);
                await Task.Delay(Backoff(attempt), ct).ConfigureAwait(false);
            }
        }
    }

    static TimeSpan Backoff(int attempt)
    {
        var baseMs = 100L << Math.Min(attempt, 5);
        var jitter = (attempt * 17L) % 50;
        return TimeSpan.FromMilliseconds(baseMs + jitter);
    }
}
