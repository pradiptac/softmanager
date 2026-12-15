# Softmanager Swift SDK (iOS / macOS)

Thin licensing client: activate / validate / deactivate + offline Ed25519 lease verification.

**Updates:** Softmanager does **not** deliver App Store / TestFlight builds. Use this SDK for licensing only; ship binaries through Apple.

## Install

Swift Package Manager — local path or git:

```swift
.package(url: "https://github.com/pradiptac/softmanager.git", branch: "main")
```

Then depend on product `Softmanager` (path `sdks/swift` when using a monorepo checkout).

Or open `Package.swift` in this folder.

## Usage

```swift
import Softmanager

let device = DeviceInfo(
    deviceId: UIDevice.current.identifierForVendor?.uuidString ?? "stable-id",
    fingerprintHash: "sha256-of-device-material",
    os: "ios",
    architecture: "aarch64"
)
let client = SoftmanagerClient(
    config: SoftmanagerConfig(
        baseURL: URL(string: "https://api.iotware.store")!,
        productCode: "LANDROP"
    ),
    device: device
)
try await client.refreshPublicKeys()
_ = try await client.activate(licenseKey: key, email: "customer@example.com")
_ = try client.validateOffline()
```

Persist `client.lease` (JSON) after activate/validate and call `restoreLease` on launch before offline checks.

API bases: production `https://api.iotware.store` · staging `https://api-staging.iotware.store`.

Conformance: `../shared-test-vectors/signed_lease_ed25519.json` (seed `0x01` public key).
