# Softmanager Go SDK

Client SDK for Go desktop apps: activate / validate / deactivate, offline Ed25519 lease verification, update check + download authorize.

```bash
cd sdks/go
go test ./...
```

```go
import (
  softmanager "github.com/pradiptac/softmanager/sdks/go"
)

device := softmanager.DeviceInfoFromFingerprint("my-device", "fingerprint-material", "", "windows", "amd64")
client := softmanager.NewClient(
  softmanager.Config{BaseURL: "https://api.iotware.store", ProductCode: "REMOTEDESK"},
  device,
  softmanager.NewMemoryLeaseStore(),
)
_ = client.RefreshPublicKeys(ctx)
_, _ = client.Activate(ctx, licenseKey, "customer@example.com")
_, _ = client.ValidateOffline(time.Now().UnixMilli())
```

Conformance vectors: `../shared-test-vectors/`. See [docs/SDK_GO.md](../../docs/SDK_GO.md).
