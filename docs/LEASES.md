# Offline leases (Phase 8)

## Format

- Claims: `LeaseClaims` (`schema_version`, `issuer`, `audience`, license/activation/device IDs, times, features, update window, `signing_key_id`).
- Encoding: UTF-8 JSON with **lexicographically sorted object keys** and no insignificant whitespace (`crypto-core::canonical_json`).
- Signature: Ed25519 over those bytes, hex-encoded (`encoding: ed25519-hex`).

## Signing material

| Item | Location |
| --- | --- |
| Private seed (32 bytes) | Worker secret / var `LEASE_SIGNING_SEED` only |
| Key id | `LEASE_SIGNING_KEY_ID` (default `lease-signing-dev-1`) |
| Public key | D1 `signing_key_metadata` + `GET /api/v1/keys/lease` |

Private keys are never stored in D1, the admin UI, SDKs, or git.

### Worker-secret threat model

A Cloudflare account or Worker compromise can mint valid leases until rotation. Treat this as an interim control-plane signer. Migration path: identical payload/signature format, minting moved to HSM/KMS or a dedicated signer service; publish a new `key_id`, retire the old public key.

## Offline validation limits

Clients can reject forged/tampered/expired leases and wrong device/product bindings using published public keys. A fully privileged local attacker who controls the client process can still ignore checks — leases raise the bar for casual modification, not DRM against hostile endpoints.

## Rotation

1. Deploy Worker with new `LEASE_SIGNING_SEED` / `LEASE_SIGNING_KEY_ID`.
2. `POST /api/v1/admin/signing-keys/publish`.
3. `POST /api/v1/admin/signing-keys/{old_key_id}/retire` when old leases should stop verifying (optional grace via `retired` still listed for verification until `valid_until`).
