# Softmanager Kotlin SDK

Path: `sdks/kotlin` — Android / JVM licensing (activate, validate, deactivate, offline Ed25519 leases).

Softmanager **does not** push Play Store APKs. Use this client for licensing; distribute binaries via Play / MDM.

## Setup

Open `sdks/kotlin` as a Gradle JVM library (`./gradlew test`). Requires JDK 21+ (Ed25519). Android min API with platform Ed25519 is 33.

## Flow

1. Stable `device_id` (e.g. `ANDROID_ID` or your own UUID) + fingerprint; set `os` to `android`.
2. `refreshPublicKeys()` → `GET /api/v1/keys/lease`
3. `activate(licenseKey, email)` with the customer’s registered email
4. Persist the signed lease; on launch `restoreLease` + `validateOffline` / periodic `validateOnline`

API bases: `https://api.iotware.store` (prod), `https://api-staging.iotware.store` (staging).

Conformance vector: `sdks/shared-test-vectors/signed_lease_ed25519.json`.
