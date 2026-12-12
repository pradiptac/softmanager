package softmanager

import "fmt"

type ErrorCode string

const (
	ErrNetwork            ErrorCode = "network"
	ErrHTTP               ErrorCode = "http"
	ErrAPI                ErrorCode = "api"
	ErrSerialize          ErrorCode = "serialize"
	ErrOfflineUnavailable ErrorCode = "offline_unavailable"
	ErrLeaseSchema        ErrorCode = "lease_schema"
	ErrLeaseWrongIssuer   ErrorCode = "lease_wrong_issuer"
	ErrLeaseEncoding      ErrorCode = "lease_encoding"
	ErrLeaseWrongDevice   ErrorCode = "lease_wrong_device"
	ErrLeaseWrongProduct  ErrorCode = "lease_wrong_product"
	ErrLeaseNotBefore     ErrorCode = "lease_not_before"
	ErrLeaseExpired       ErrorCode = "lease_expired"
	ErrLeaseUnknownKey    ErrorCode = "lease_unknown_key"
	ErrLeaseBadSignature  ErrorCode = "lease_bad_signature"
	ErrArtifactHash       ErrorCode = "artifact_hash"
)

type Error struct {
	Code    ErrorCode
	Message string
}

func (e *Error) Error() string {
	return fmt.Sprintf("%s: %s", e.Code, e.Message)
}

func errf(code ErrorCode, msg string) error {
	return &Error{Code: code, Message: msg}
}
