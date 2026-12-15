# Softmanager Kotlin SDK (Android / JVM)

Thin licensing client: activate / validate / deactivate + offline Ed25519 lease verification.

**Updates:** Softmanager does **not** push Play Store / sideload APKs. Use this SDK for licensing only.

Requires **JDK 21+** (Ed25519 via `java.security`). On Android, min API that ships Ed25519 is **33** (Android 13); for older devices wrap with BouncyCastle or raise minSdk.

## Install

Publish locally or copy sources:

```kotlin
// settings.gradle.kts — include as composite build, or:
implementation(project(":softmanager-sdk"))
```

From this folder:

```bash
./gradlew test
```

## Usage

```kotlin
val device = DeviceInfo(
    deviceId = Settings.Secure.getString(contentResolver, Settings.Secure.ANDROID_ID),
    fingerprintHash = "sha256-of-device-material",
    os = "android",
    architecture = "aarch64",
)
val client = SoftmanagerClient(
    SoftmanagerConfig(baseUrl = "https://api.iotware.store", productCode = "LANDROP"),
    device,
)
client.refreshPublicKeys()
client.activate(licenseKey = key, email = "customer@example.com")
client.validateOffline()
```

Persist `client.lease` JSON after activate/validate; call `restoreLease` on cold start.

API bases: production `https://api.iotware.store` · staging `https://api-staging.iotware.store`.

Conformance: `../shared-test-vectors/signed_lease_ed25519.json` (seed `0x01` public key).
