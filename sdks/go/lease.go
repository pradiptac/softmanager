package softmanager

import "strconv"

const (
	leaseSchemaVersion = "1"
	leaseIssuer        = "softmanager"
)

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

	notBefore, err := strconv.ParseInt(lease.Claims.NotBefore, 10, 64)
	if err != nil {
		notBefore = 0
	}
	expires, err := strconv.ParseInt(lease.Claims.ExpiresAt, 10, 64)
	if err != nil {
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
