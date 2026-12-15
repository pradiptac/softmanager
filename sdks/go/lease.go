package softmanager

import (
	"strconv"
	"strings"
	"time"
)

const (
	leaseSchemaVersion = "1"
	leaseIssuer        = "softmanager"
)

// ParseInstantMs accepts epoch-millis strings or RFC3339 / ISO-8601.
func ParseInstantMs(raw string) (int64, bool) {
	s := strings.TrimSpace(raw)
	if s == "" {
		return 0, false
	}
	if n, err := strconv.ParseInt(s, 10, 64); err == nil {
		return n, true
	}
	if t, err := time.Parse(time.RFC3339Nano, s); err == nil {
		return t.UTC().UnixMilli(), true
	}
	if t, err := time.Parse(time.RFC3339, s); err == nil {
		return t.UTC().UnixMilli(), true
	}
	return 0, false
}

// VerifyLease checks Ed25519 signature and binding rules for an offline lease.
func VerifyLease(
	lease *SignedLease,
	publicKeyHex string,
	nowMs int64,
	expectedDeviceID, expectedProductCode string,
) error {
	if lease.Claims.SchemaVersion != leaseSchemaVersion {
		return errf(ErrLeaseSchema, "unsupported schema version")
	}
	if lease.Claims.Issuer != leaseIssuer {
		return errf(ErrLeaseWrongIssuer, "issuer mismatch")
	}
	if lease.Encoding != "ed25519-hex" {
		return errf(ErrLeaseEncoding, "unsupported encoding")
	}
	if expectedDeviceID != "" && lease.Claims.DeviceID != expectedDeviceID {
		return errf(ErrLeaseWrongDevice, "device mismatch")
	}
	if expectedProductCode != "" &&
		(lease.Claims.ProductCode != expectedProductCode || lease.Claims.Audience != expectedProductCode) {
		return errf(ErrLeaseWrongProduct, "product mismatch")
	}

	notBefore, ok := ParseInstantMs(lease.Claims.NotBefore)
	if !ok {
		notBefore = 0
	}
	expires, ok := ParseInstantMs(lease.Claims.ExpiresAt)
	if !ok {
		expires = 1<<63 - 1
	}
	if nowMs < notBefore {
		return errf(ErrLeaseNotBefore, "lease not yet valid")
	}
	if nowMs > expires {
		return errf(ErrLeaseExpired, "lease expired")
	}

	msg, err := CanonicalJSON(lease.Claims)
	if err != nil {
		return err
	}
	return verifyEd25519(publicKeyHex, msg, lease.Signature)
}
