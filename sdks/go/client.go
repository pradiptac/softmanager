package softmanager

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"math/rand"
	"net/http"
	"strconv"
	"strings"
	"time"
)

const (
	sdkVersion         = "0.1.0"
	maxRetries         = 4
	offlineClockSkewMs = 60_000
)

type Config struct {
	BaseURL        string
	ProductCode    string
	Timeout        time.Duration
	OfflineGraceMs int64
	HTTPClient     *http.Client
}

type Client struct {
	cfg        Config
	http       *http.Client
	device     DeviceInfo
	store      LeaseStore
	publicKeys map[string]string
}

func NewClient(cfg Config, device DeviceInfo, store LeaseStore) *Client {
	if cfg.Timeout == 0 {
		cfg.Timeout = 15 * time.Second
	}
	hc := cfg.HTTPClient
	if hc == nil {
		hc = &http.Client{Timeout: cfg.Timeout}
	}
	return &Client{
		cfg:        cfg,
		http:       hc,
		device:     device,
		store:      store,
		publicKeys: map[string]string{},
	}
}

func (c *Client) CachedLease() (*SignedLease, error) {
	return c.store.Load()
}

func (c *Client) RegisterPublicKey(keyID, publicKeyHex string) {
	c.publicKeys[keyID] = publicKeyHex
}

func (c *Client) RefreshPublicKeys(ctx context.Context) error {
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/keys/lease"
	var out struct {
		Items []struct {
			KeyID     string `json:"key_id"`
			PublicKey string `json:"public_key"`
			Status    string `json:"status"`
		} `json:"items"`
	}
	if err := c.getJSON(ctx, url, &out); err != nil {
		return err
	}
	c.publicKeys = map[string]string{}
	for _, item := range out.Items {
		if item.Status == "active" || item.Status == "retired" {
			c.publicKeys[item.KeyID] = item.PublicKey
		}
	}
	return nil
}

func (c *Client) Activate(ctx context.Context, licenseKey, email string) (*ActivateLicenseResponse, error) {
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/licenses/activate"
	body := ActivateLicenseRequest{
		ProductCode: c.cfg.ProductCode,
		LicenseKey:  licenseKey,
		Device:      c.device,
		Email:       strings.TrimSpace(strings.ToLower(email)),
		SDKVersion:  sdkVersion,
	}
	var out ActivateLicenseResponse
	if err := c.postJSON(ctx, url, body, &out); err != nil {
		return nil, err
	}
	if err := c.store.Save(&out.Lease); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) ValidateOnline(ctx context.Context) (*ValidateLicenseResponse, error) {
	lease, err := c.store.Load()
	if err != nil {
		return nil, err
	}
	if lease == nil {
		return nil, errf(ErrOfflineUnavailable, "no cached lease")
	}
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/licenses/validate"
	body := ValidateLicenseRequest{
		ActivationID: lease.Claims.ActivationID,
		LeaseID:      lease.Claims.LeaseID,
		SDKVersion:   sdkVersion,
	}
	var out ValidateLicenseResponse
	if err := c.postJSON(ctx, url, body, &out); err != nil {
		return nil, err
	}
	if err := c.store.Save(&out.Lease); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) Deactivate(ctx context.Context) (*DeactivateLicenseResponse, error) {
	lease, err := c.store.Load()
	if err != nil {
		return nil, err
	}
	if lease == nil {
		return nil, errf(ErrOfflineUnavailable, "no cached lease")
	}
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/licenses/deactivate"
	body := DeactivateLicenseRequest{
		ActivationID: lease.Claims.ActivationID,
		Reason:       "client",
	}
	var out DeactivateLicenseResponse
	if err := c.postJSON(ctx, url, body, &out); err != nil {
		return nil, err
	}
	_ = c.store.Clear()
	return &out, nil
}

func (c *Client) ValidateOffline(nowMs int64) (*SignedLease, error) {
	lease, err := c.store.Load()
	if err != nil {
		return nil, err
	}
	if lease == nil {
		return nil, errf(ErrOfflineUnavailable, "no cached lease")
	}
	pk, ok := c.publicKeys[lease.Claims.SigningKeyID]
	if !ok {
		return nil, errf(ErrLeaseUnknownKey, "signing key not registered")
	}
	notBefore, errNB := strconv.ParseInt(lease.Claims.NotBefore, 10, 64)
	if errNB != nil {
		notBefore = 0
	}
	expires, errExp := strconv.ParseInt(lease.Claims.ExpiresAt, 10, 64)
	if errExp != nil {
		expires = 1<<63 - 1
	}
	if nowMs+offlineClockSkewMs < notBefore {
		return nil, errf(ErrLeaseNotBefore, "lease not yet valid")
	}
	if nowMs > expires+c.cfg.OfflineGraceMs {
		return nil, errf(ErrLeaseExpired, "lease expired")
	}
	probe := nowMs
	if probe < notBefore {
		probe = notBefore
	}
	if probe > expires {
		probe = expires
	}
	if err := VerifyLease(lease, pk, probe, c.device.DeviceID, c.cfg.ProductCode); err != nil {
		return nil, err
	}
	return lease, nil
}

func (c *Client) CheckUpdate(ctx context.Context, req UpdateCheckRequest) (json.RawMessage, error) {
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/updates/check"
	var out json.RawMessage
	if err := c.postJSON(ctx, url, req, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) ReportUpdateResult(ctx context.Context, req UpdateResultRequest) (json.RawMessage, error) {
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/client/update-result"
	if req.ActivationID == "" {
		lease, err := c.store.Load()
		if err != nil {
			return nil, err
		}
		if lease != nil {
			req.ActivationID = lease.Claims.ActivationID
		}
	}
	var out json.RawMessage
	if err := c.postJSON(ctx, url, req, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) AuthorizeDownload(ctx context.Context, req AuthorizeDownloadRequest) (json.RawMessage, error) {
	url := strings.TrimRight(c.cfg.BaseURL, "/") + "/api/v1/updates/download-authorize"
	var out json.RawMessage
	if err := c.postJSON(ctx, url, req, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) getJSON(ctx context.Context, url string, out any) error {
	return c.doJSON(ctx, http.MethodGet, url, nil, out)
}

func (c *Client) postJSON(ctx context.Context, url string, body any, out any) error {
	return c.doJSON(ctx, http.MethodPost, url, body, out)
}

func (c *Client) doJSON(ctx context.Context, method, url string, body any, out any) error {
	var payload []byte
	var err error
	if body != nil {
		payload, err = json.Marshal(body)
		if err != nil {
			return errf(ErrSerialize, err.Error())
		}
	}
	var last error
	for attempt := 0; attempt <= maxRetries; attempt++ {
		if attempt > 0 {
			sleep := time.Duration(50<<attempt)*time.Millisecond + time.Duration(rand.Intn(40))*time.Millisecond
			select {
			case <-ctx.Done():
				return ctx.Err()
			case <-time.After(sleep):
			}
		}
		var rdr io.Reader
		if payload != nil {
			rdr = bytes.NewReader(payload)
		}
		req, err := http.NewRequestWithContext(ctx, method, url, rdr)
		if err != nil {
			return errf(ErrNetwork, err.Error())
		}
		if payload != nil {
			req.Header.Set("content-type", "application/json")
		}
		resp, err := c.http.Do(req)
		if err != nil {
			last = errf(ErrNetwork, err.Error())
			continue
		}
		raw, _ := io.ReadAll(resp.Body)
		_ = resp.Body.Close()
		if resp.StatusCode >= 500 || resp.StatusCode == 429 {
			last = errf(ErrHTTP, fmt.Sprintf("status %d", resp.StatusCode))
			continue
		}
		if resp.StatusCode >= 400 {
			return errf(ErrAPI, fmt.Sprintf("status %d: %s", resp.StatusCode, truncate(string(raw), 200)))
		}
		if out == nil || len(raw) == 0 {
			return nil
		}
		if err := json.Unmarshal(raw, out); err != nil {
			return errf(ErrSerialize, err.Error())
		}
		return nil
	}
	if last == nil {
		last = errf(ErrNetwork, "exhausted retries")
	}
	return last
}

func truncate(s string, n int) string {
	if len(s) <= n {
		return s
	}
	return s[:n] + "…"
}

// DeviceInfoFromFingerprint builds a stable device id from fingerprint material.
func DeviceInfoFromFingerprint(deviceID, fingerprintMaterial, name, osName, arch string) DeviceInfo {
	fp := Sha256Hex([]byte(fingerprintMaterial))
	return DeviceInfo{
		DeviceID:        deviceID,
		FingerprintHash: fp,
		Name:            name,
		OS:              osName,
		Architecture:    arch,
	}
}
