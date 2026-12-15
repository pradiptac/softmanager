# Softmanager Swift SDK

Path: `sdks/swift` — iOS / macOS licensing (activate, validate, deactivate, offline Ed25519 leases).

Softmanager **does not** update App Store builds. Use this client for licensing; ship binaries through Apple.

## Setup

Swift Package Manager (local checkout of `sdks/swift`, or the monorepo).

## Flow

1. Stable `device_id` (e.g. `identifierForVendor`) + fingerprint hash; set `os` to `ios` and `architecture` to `aarch64`.
2. `refreshPublicKeys()` → `GET /api/v1/keys/lease`
3. `activate(licenseKey:email:)` with the customer’s registered email
4. Persist the signed lease; on launch `restoreLease` + `validateOffline` / periodic `validateOnline`

API bases: `https://api.iotware.store` (prod), `https://api-staging.iotware.store` (staging).

Conformance vector: `sdks/shared-test-vectors/signed_lease_ed25519.json`.
