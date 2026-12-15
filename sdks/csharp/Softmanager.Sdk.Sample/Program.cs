using Softmanager.Sdk;

// Sample: activate → offline validate → check updates.
// Usage: Softmanager.Sdk.Sample <baseUrl> <productCode> <licenseKey> <email>

if (args.Length < 4)
{
    Console.Error.WriteLine("Usage: Softmanager.Sdk.Sample <baseUrl> <productCode> <licenseKey> <email>");
    return 2;
}

var baseUrl = args[0];
var product = args[1];
var key = args[2];
var email = args[3];

var device = new DeviceInfo
{
    DeviceId = Environment.MachineName + "-csharp",
    FingerprintHash = SoftmanagerCrypto.Sha256Hex(System.Text.Encoding.UTF8.GetBytes(Environment.MachineName)),
    Name = Environment.MachineName,
    Os = Environment.OSVersion.ToString(),
    Architecture = System.Runtime.InteropServices.RuntimeInformation.OSArchitecture.ToString(),
};

using var client = new SoftmanagerClient(
    new SoftmanagerClientOptions { BaseUrl = baseUrl, ProductCode = product },
    device,
    new MemoryLeaseStore());

await client.RefreshPublicKeysAsync();
var act = await client.ActivateAsync(key, email);
Console.WriteLine($"activated {act.ActivationId} status={act.Status}");

var offline = client.ValidateOffline(DateTimeOffset.UtcNow.ToUnixTimeMilliseconds());
var ents = EntitlementView.FromLease(offline);
Console.WriteLine($"offline ok; features={string.Join(',', ents.Features)}; channels={string.Join(',', ents.AllowedChannels)}");

var check = await client.CheckUpdateAsync("0.0.1", "windows", "x86_64");
Console.WriteLine($"update_available={check.UpdateAvailable} type={check.UpdateType} target={check.TargetVersion}");
return 0;
