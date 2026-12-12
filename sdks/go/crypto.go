package softmanager

import (
	"crypto/ed25519"
	"crypto/sha256"
	"encoding/hex"
	"strings"
)

func hexDecode(s string) ([]byte, error) {
	s = strings.TrimSpace(s)
	b, err := hex.DecodeString(s)
	if err != nil {
		return nil, err
	}
	return b, nil
}

func verifyEd25519(publicKeyHex string, message []byte, signatureHex string) error {
	pk, err := hexDecode(publicKeyHex)
	if err != nil || len(pk) != ed25519.PublicKeySize {
		return errf(ErrLeaseUnknownKey, "public key must be 32-byte hex")
	}
	sig, err := hexDecode(signatureHex)
	if err != nil || len(sig) != ed25519.SignatureSize {
		return errf(ErrLeaseBadSignature, "signature must be 64-byte hex")
	}
	if !ed25519.Verify(pk, message, sig) {
		return errf(ErrLeaseBadSignature, "signature verification failed")
	}
	return nil
}

// Sha256Hex returns lowercase hex SHA-256 of bytes.
func Sha256Hex(data []byte) string {
	sum := sha256.Sum256(data)
	return hex.EncodeToString(sum[:])
}

// VerifyArtifactSHA256 checks artifact bytes against an expected hex digest.
func VerifyArtifactSHA256(data []byte, expectedHex string) error {
	got := Sha256Hex(data)
	if !strings.EqualFold(got, strings.TrimSpace(expectedHex)) {
		return errf(ErrArtifactHash, "sha256 mismatch")
	}
	return nil
}
