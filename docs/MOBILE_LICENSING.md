# Mobile licensing (iOS / Android)

Softmanager can **license and entitle** mobile apps. It does **not** deliver or apply App Store / Play Store updates.

## Operator setup

1. **Products** — create the product (`product_code`, e.g. `LANDROP`).
2. **Platforms** — add `ios` / `android` with the right architecture (`aarch64`, `armv7`, …). Platforms gate **updates**, not activation; still record them for inventory.
3. **License plans** — seats, duration, channels.
4. **Customers** — registered email (required on activate when the customer has an email).
5. **Licenses** — issue a key (shown once).

## App integration

Call the same REST API as desktop:

| Step | Endpoint |
| --- | --- |
| Activate | `POST /api/v1/licenses/activate` |
| Validate | `POST /api/v1/licenses/validate` |
| Deactivate | `POST /api/v1/licenses/deactivate` |
| Lease keys | `GET /api/v1/keys/lease` |

Send `device.os` as `ios` or `android`, a **stable** `device_id`, and `fingerprint_hash`.

Prefer the thin clients:

- Swift — [SDK_SWIFT.md](./SDK_SWIFT.md) (`sdks/swift`)
- Kotlin — [SDK_KOTLIN.md](./SDK_KOTLIN.md) (`sdks/kotlin`)

Or implement HTTPS + Ed25519 lease verify yourself (see shared test vectors).

## Updates

Keep using App Store Connect / Google Play Console (or enterprise MDM) for binaries. Do **not** wire Softmanager `updates/check` / R2 download into mobile store builds unless you have a custom non-store distribution channel.
