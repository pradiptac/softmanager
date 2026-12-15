package softmanager

type DeviceInfo struct {
	DeviceID        string `json:"device_id"`
	FingerprintHash string `json:"fingerprint_hash"`
	Name            string `json:"name,omitempty"`
	OS              string `json:"os,omitempty"`
	Architecture    string `json:"architecture,omitempty"`
}

type LeaseClaims struct {
	SchemaVersion   string   `json:"schema_version"`
	Issuer          string   `json:"issuer"`
	Audience        string   `json:"audience"`
	LeaseID         string   `json:"lease_id"`
	LicenseID       string   `json:"license_id"`
	ActivationID    string   `json:"activation_id"`
	ProductCode     string   `json:"product_code"`
	DeviceID        string   `json:"device_id"`
	IssuedAt        string   `json:"issued_at"`
	NotBefore       string   `json:"not_before"`
	ExpiresAt       string   `json:"expires_at"`
	Features        []string `json:"features"`
	UpdatesUntil    *string  `json:"updates_until,omitempty"`
	AllowedChannels []string `json:"allowed_channels"`
	SigningKeyID    string   `json:"signing_key_id"`
}

type SignedLease struct {
	Claims    LeaseClaims `json:"claims"`
	Signature string      `json:"signature"`
	Encoding  string      `json:"encoding"`
}

type EntitlementView struct {
	Features        []string
	UpdatesUntil    *string
	AllowedChannels []string
}

func EntitlementsFromLease(lease *SignedLease) EntitlementView {
	return EntitlementView{
		Features:        append([]string(nil), lease.Claims.Features...),
		UpdatesUntil:    lease.Claims.UpdatesUntil,
		AllowedChannels: append([]string(nil), lease.Claims.AllowedChannels...),
	}
}

type ActivateLicenseRequest struct {
	ProductCode        string     `json:"product_code"`
	LicenseKey         string     `json:"license_key"`
	Device             DeviceInfo `json:"device"`
	Email              string     `json:"email,omitempty"`
	ApplicationVersion string     `json:"application_version,omitempty"`
	SDKVersion         string     `json:"sdk_version,omitempty"`
}

type ActivateLicenseResponse struct {
	ActivationID string      `json:"activation_id"`
	Lease        SignedLease `json:"lease"`
}

type ValidateLicenseRequest struct {
	ActivationID string `json:"activation_id"`
	LeaseID      string `json:"lease_id,omitempty"`
	SDKVersion   string `json:"sdk_version,omitempty"`
}

type ValidateLicenseResponse struct {
	Lease SignedLease `json:"lease"`
}

type DeactivateLicenseRequest struct {
	ActivationID string `json:"activation_id"`
	Reason       string `json:"reason,omitempty"`
}

type DeactivateLicenseResponse struct {
	Status string `json:"status"`
}

type UpdateCheckRequest struct {
	ProductCode            string `json:"product_code"`
	Channel                string `json:"channel"`
	Platform               string `json:"platform"`
	Architecture           string `json:"architecture"`
	CurrentVersion         string `json:"current_version"`
	ActivationID           string `json:"activation_id,omitempty"`
	InstalledArtifactHash  string `json:"installed_artifact_hash,omitempty"`
}

type UpdateResultRequest struct {
	ActivationID string `json:"activation_id"`
	ReleaseID    string `json:"release_id"`
	Result       string `json:"result"`
	FromVersion  string `json:"from_version,omitempty"`
	ToVersion    string `json:"to_version,omitempty"`
	ErrorCode    string `json:"error_code,omitempty"`
}

type AuthorizeDownloadRequest struct {
	ReleaseID    string `json:"release_id"`
	ActivationID string `json:"activation_id,omitempty"`
	Kind         string `json:"kind,omitempty"`
}
