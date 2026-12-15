package softmanager_test

import (
	"encoding/json"
	"os"
	"path/filepath"
	"testing"

	softmanager "github.com/pradiptac/softmanager/sdks/go"
)

// crypto_core::KeyPair::from_seed([0x01; 32]).public_key_hex()
const devPublicKeyHex = "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c"

func vectorPath(t *testing.T, name string) string {
	t.Helper()
	p := filepath.Join("..", "shared-test-vectors", name)
	if _, err := os.Stat(p); err != nil {
		t.Fatalf("vector %s: %v", p, err)
	}
	return p
}

func TestParseInstantMs(t *testing.T) {
	ms, ok := softmanager.ParseInstantMs("1700000000000")
	if !ok || ms != 1700000000000 {
		t.Fatalf("millis: got %d ok=%v", ms, ok)
	}
	ms, ok = softmanager.ParseInstantMs("2026-01-01T00:00:00.000Z")
	if !ok || ms <= 0 {
		t.Fatalf("rfc3339: got %d ok=%v", ms, ok)
	}
	if _, ok := softmanager.ParseInstantMs(""); ok {
		t.Fatal("empty should fail")
	}
}

func TestSignedLeaseVector(t *testing.T) {
	raw, err := os.ReadFile(vectorPath(t, "signed_lease_ed25519.json"))
	if err != nil {
		t.Fatal(err)
	}
	var lease softmanager.SignedLease
	if err := json.Unmarshal(raw, &lease); err != nil {
		t.Fatal(err)
	}
	if err := softmanager.VerifyLease(
		&lease,
		devPublicKeyHex,
		2000,
		"stable-client-generated-id",
		"REMOTEDESK",
	); err != nil {
		t.Fatalf("verify: %v", err)
	}
	ents := softmanager.EntitlementsFromLease(&lease)
	if len(ents.Features) != 1 || ents.Features[0] != "feature.remote_access" {
		t.Fatalf("features: %#v", ents.Features)
	}
	if len(ents.AllowedChannels) != 1 || ents.AllowedChannels[0] != "stable" {
		t.Fatalf("channels: %#v", ents.AllowedChannels)
	}
}

func TestExpiredLeaseRejected(t *testing.T) {
	raw, err := os.ReadFile(vectorPath(t, "signed_lease_ed25519.json"))
	if err != nil {
		t.Fatal(err)
	}
	var lease softmanager.SignedLease
	if err := json.Unmarshal(raw, &lease); err != nil {
		t.Fatal(err)
	}
	err = softmanager.VerifyLease(&lease, devPublicKeyHex, 9000, "", "")
	if err == nil {
		t.Fatal("expected expiry error")
	}
	se, ok := err.(*softmanager.Error)
	if !ok || se.Code != softmanager.ErrLeaseExpired {
		t.Fatalf("got %v", err)
	}
}

func TestCanonicalJSONSortsKeys(t *testing.T) {
	out, err := softmanager.CanonicalJSON(map[string]any{"b": 1, "a": 2})
	if err != nil {
		t.Fatal(err)
	}
	if string(out) != `{"a":2,"b":1}` {
		t.Fatalf("got %s", out)
	}
}

func TestArtifactHash(t *testing.T) {
	bytes := []byte("softmanager-phase21-go")
	hex := softmanager.Sha256Hex(bytes)
	if err := softmanager.VerifyArtifactSHA256(bytes, hex); err != nil {
		t.Fatal(err)
	}
	if err := softmanager.VerifyArtifactSHA256(bytes, "00"); err == nil {
		t.Fatal("expected mismatch")
	}
}

func TestOfflineValidateUsesRegisteredKey(t *testing.T) {
	raw, err := os.ReadFile(vectorPath(t, "signed_lease_ed25519.json"))
	if err != nil {
		t.Fatal(err)
	}
	var lease softmanager.SignedLease
	if err := json.Unmarshal(raw, &lease); err != nil {
		t.Fatal(err)
	}
	store := softmanager.NewMemoryLeaseStore()
	if err := store.Save(&lease); err != nil {
		t.Fatal(err)
	}
	client := softmanager.NewClient(
		softmanager.Config{BaseURL: "http://localhost", ProductCode: "REMOTEDESK"},
		softmanager.DeviceInfo{DeviceID: "stable-client-generated-id", FingerprintHash: "fp"},
		store,
	)
	client.RegisterPublicKey("lease-signing-dev-1", devPublicKeyHex)
	ok, err := client.ValidateOffline(2000)
	if err != nil {
		t.Fatal(err)
	}
	if ok.Claims.LeaseID != "lease-1" {
		t.Fatalf("lease id %s", ok.Claims.LeaseID)
	}
}
