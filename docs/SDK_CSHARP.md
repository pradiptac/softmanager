# C# / .NET SDK (Phase 14)

Location: [`sdks/csharp/`](../sdks/csharp/).

- Typed models mirror `api-contracts`.
- `LeaseVerifier` + `CanonicalJson` match Rust `licensing-core` / `crypto-core`.
- `SoftmanagerClient` covers activate, validate, deactivate, offline check, update check, download authorize.
- Storage: `ILeaseStore` (`MemoryLeaseStore`, `FileLeaseStore`).
- Conformance: shared vectors under `sdks/shared-test-vectors/`.

```bash
cd sdks/csharp && dotnet test
```
