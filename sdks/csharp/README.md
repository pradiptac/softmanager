# Softmanager C# / .NET SDK

Implements the same Softmanager HTTP + Ed25519 lease protocol as the Rust SDK.

## Projects

| Project | Role |
| --- | --- |
| `Softmanager.Sdk` | Client library (net8.0) |
| `Softmanager.Sdk.Tests` | Unit + shared-vector conformance |
| `Softmanager.Sdk.Sample` | Console activate / offline / update check |

## Build & test

Requires [.NET 8 SDK](https://dotnet.microsoft.com/download).

```bash
cd sdks/csharp
dotnet test
```

Conformance uses `sdks/shared-test-vectors/signed_lease_ed25519.json` (seed `0x01` public key).

## Usage

```csharp
using Softmanager.Sdk;

using var client = new SoftmanagerClient(
    new SoftmanagerClientOptions { BaseUrl = "https://api.example", ProductCode = "REMOTEDESK" },
    new DeviceInfo { DeviceId = "device-1", FingerprintHash = "fp" },
    new MemoryLeaseStore());

await client.RefreshPublicKeysAsync();
await client.ActivateAsync("LICENSE-KEY", "customer@example.com");
client.ValidateOffline(DateTimeOffset.UtcNow.ToUnixTimeMilliseconds());
await client.CheckUpdateAsync("1.0.0", "windows", "x86_64");
```

Private signing keys never ship with the SDK. Artifact integrity: `SoftmanagerCrypto.VerifyArtifactSha256`.
