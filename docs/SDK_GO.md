# Go SDK (Phase 21)

Location: [`sdks/go/`](../sdks/go/).

Built for company desktop apps written in Go (alongside the existing Rust SDK).

## Capabilities

| Area | Status |
| --- | --- |
| Activate / validate / deactivate | Online against `/api/v1/licenses/*` |
| Public key refresh | `GET /api/v1/keys/lease` |
| Offline lease verify | Ed25519 + device/product binding + offline grace |
| Entitlement view | Features / channels / `updates_until` from lease |
| Updates | `CheckUpdate` + `AuthorizeDownload` |
| Artifact SHA-256 | `VerifyArtifactSHA256` |

## Design

- Same protocol as Rust / C# / C++ SDKs.
- `CanonicalJSON` matches `crypto_core` key ordering.
- Storage: `MemoryLeaseStore`, `FileLeaseStore` (0600).
- Retries: exponential backoff + jitter on 5xx/429.

```bash
cd sdks/go && go test ./...
```
