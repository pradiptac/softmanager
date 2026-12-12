-- Phase 2 core schema for softmanager.
-- Timestamp convention: UTC ISO-8601 text (e.g. 2026-03-11T18:00:00.000Z).
-- Identifiers: opaque UUID strings in TEXT columns named `id`.
-- Never store plaintext license keys or private signing key material.

PRAGMA foreign_keys = ON;

------------------------------------------------------------------------
-- Products
------------------------------------------------------------------------

CREATE TABLE products (
    id TEXT PRIMARY KEY NOT NULL,
    product_code TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive', 'archived')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (product_code)
);

CREATE TABLE product_platforms (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    os TEXT NOT NULL,
    architecture TEXT NOT NULL,
    installer_type TEXT,
    is_supported INTEGER NOT NULL DEFAULT 1 CHECK (is_supported IN (0, 1)),
    created_at TEXT NOT NULL,
    UNIQUE (product_id, os, architecture)
);

CREATE INDEX idx_product_platforms_product ON product_platforms(product_id);

------------------------------------------------------------------------
-- Customers
------------------------------------------------------------------------

CREATE TABLE customers (
    id TEXT PRIMARY KEY NOT NULL,
    customer_code TEXT NOT NULL COLLATE NOCASE,
    company_name TEXT NOT NULL,
    contact_name TEXT,
    email TEXT,
    phone TEXT,
    address TEXT,
    gstin TEXT,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive', 'archived')),
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (customer_code)
);

CREATE INDEX idx_customers_email ON customers(email);
CREATE INDEX idx_customers_status ON customers(status);
CREATE INDEX idx_customers_company_name ON customers(company_name);

------------------------------------------------------------------------
-- License plans & licenses
------------------------------------------------------------------------

CREATE TABLE license_plans (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    name TEXT NOT NULL,
    license_model TEXT NOT NULL
        CHECK (license_model IN (
            'perpetual',
            'subscription',
            'trial',
            'lifetime_usage_expiring_updates',
            'device_limited',
            'user_limited',
            'concurrent'
        )),
    default_activation_limit INTEGER,
    default_user_limit INTEGER,
    default_duration_days INTEGER,
    configuration_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive', 'archived')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (product_id, name)
);

CREATE INDEX idx_license_plans_product ON license_plans(product_id);

CREATE TABLE licenses (
    id TEXT PRIMARY KEY NOT NULL,
    license_key_hash TEXT NOT NULL,
    license_key_hint TEXT NOT NULL,
    customer_id TEXT NOT NULL REFERENCES customers(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    license_plan_id TEXT REFERENCES license_plans(id),
    license_type TEXT NOT NULL
        CHECK (license_type IN (
            'perpetual',
            'subscription',
            'trial',
            'lifetime_usage_expiring_updates',
            'device_limited',
            'user_limited',
            'concurrent'
        )),
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN (
            'draft',
            'active',
            'suspended',
            'expired',
            'revoked',
            'renewed'
        )),
    issued_at TEXT NOT NULL,
    starts_at TEXT NOT NULL,
    expires_at TEXT,
    activation_limit INTEGER,
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (license_key_hash)
);

CREATE INDEX idx_licenses_customer ON licenses(customer_id);
CREATE INDEX idx_licenses_product ON licenses(product_id);
CREATE INDEX idx_licenses_status ON licenses(status);
CREATE INDEX idx_licenses_product_status ON licenses(product_id, status);
CREATE INDEX idx_licenses_hint ON licenses(license_key_hint);

CREATE TABLE license_entitlements (
    id TEXT PRIMARY KEY NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id),
    entitlement_code TEXT NOT NULL,
    value_json TEXT NOT NULL DEFAULT 'true',
    valid_from TEXT,
    valid_until TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (license_id, entitlement_code, valid_from)
);

CREATE INDEX idx_license_entitlements_license ON license_entitlements(license_id);
CREATE INDEX idx_license_entitlements_code ON license_entitlements(entitlement_code);

-- Separate from license expiry: update rights are independent of usage rights.
CREATE TABLE update_entitlements (
    id TEXT PRIMARY KEY NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id),
    starts_at TEXT NOT NULL,
    ends_at TEXT,
    allowed_channels_json TEXT NOT NULL DEFAULT '["stable"]',
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'expired', 'suspended', 'revoked')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_update_entitlements_license ON update_entitlements(license_id);
CREATE INDEX idx_update_entitlements_status ON update_entitlements(status);

CREATE TABLE license_activations (
    id TEXT PRIMARY KEY NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id),
    product_id TEXT NOT NULL REFERENCES products(id),
    device_id TEXT NOT NULL,
    device_fingerprint_hash TEXT NOT NULL,
    device_name TEXT,
    os TEXT,
    architecture TEXT,
    software_version TEXT,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'deactivated', 'superseded')),
    activated_at TEXT NOT NULL,
    last_validated_at TEXT,
    deactivated_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Only one active activation per (license, device_id).
CREATE UNIQUE INDEX uq_license_activations_active_device
    ON license_activations(license_id, device_id)
    WHERE status = 'active';

CREATE INDEX idx_license_activations_license_status
    ON license_activations(license_id, status);
CREATE INDEX idx_license_activations_fingerprint
    ON license_activations(device_fingerprint_hash);
CREATE INDEX idx_license_activations_product
    ON license_activations(product_id);

CREATE TABLE license_events (
    id TEXT PRIMARY KEY NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id),
    activation_id TEXT REFERENCES license_activations(id),
    event_type TEXT NOT NULL,
    event_result TEXT NOT NULL,
    request_id TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL
);

CREATE INDEX idx_license_events_license_created
    ON license_events(license_id, created_at);
CREATE INDEX idx_license_events_request ON license_events(request_id);

------------------------------------------------------------------------
-- Releases & updates
------------------------------------------------------------------------

CREATE TABLE release_channels (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    channel_code TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive', 'archived')),
    created_at TEXT NOT NULL,
    UNIQUE (product_id, channel_code)
);

CREATE INDEX idx_release_channels_product ON release_channels(product_id);

CREATE TABLE releases (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    channel_id TEXT NOT NULL REFERENCES release_channels(id),
    version TEXT NOT NULL,
    platform TEXT NOT NULL,
    architecture TEXT NOT NULL,
    release_type TEXT NOT NULL DEFAULT 'full'
        CHECK (release_type IN ('full', 'patch', 'hotfix')),
    minimum_supported_version TEXT,
    mandatory INTEGER NOT NULL DEFAULT 0 CHECK (mandatory IN (0, 1)),
    status TEXT NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft', 'published', 'yanked', 'archived')),
    release_notes TEXT,
    manifest_object_key TEXT,
    manifest_sha256 TEXT,
    manifest_signature TEXT,
    signing_key_id TEXT,
    published_at TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (product_id, channel_id, version, platform, architecture)
);

CREATE INDEX idx_releases_product_channel ON releases(product_id, channel_id);
CREATE INDEX idx_releases_status ON releases(status);
CREATE INDEX idx_releases_lookup
    ON releases(product_id, platform, architecture, status);

CREATE TABLE release_files (
    id TEXT PRIMARY KEY NOT NULL,
    release_id TEXT NOT NULL REFERENCES releases(id),
    file_type TEXT NOT NULL
        CHECK (file_type IN (
            'full_installer',
            'differential_patch',
            'symbols',
            'manifest',
            'other'
        )),
    file_name TEXT NOT NULL,
    object_key TEXT NOT NULL,
    file_size INTEGER NOT NULL CHECK (file_size >= 0),
    sha256 TEXT NOT NULL,
    signature TEXT,
    signing_key_id TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (release_id, object_key)
);

CREATE INDEX idx_release_files_release ON release_files(release_id);
CREATE INDEX idx_release_files_sha256 ON release_files(sha256);

CREATE TABLE release_deltas (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    platform TEXT NOT NULL,
    architecture TEXT NOT NULL,
    from_version TEXT NOT NULL,
    to_release_id TEXT NOT NULL REFERENCES releases(id),
    patch_file_id TEXT NOT NULL REFERENCES release_files(id),
    patch_format TEXT NOT NULL,
    base_artifact_hash TEXT NOT NULL,
    result_artifact_hash TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive', 'invalid')),
    created_at TEXT NOT NULL,
    UNIQUE (product_id, platform, architecture, from_version, to_release_id)
);

CREATE INDEX idx_release_deltas_lookup
    ON release_deltas(product_id, platform, architecture, from_version, status);

CREATE TABLE release_rollouts (
    id TEXT PRIMARY KEY NOT NULL,
    release_id TEXT NOT NULL REFERENCES releases(id),
    rollout_percentage INTEGER NOT NULL
        CHECK (rollout_percentage >= 0 AND rollout_percentage <= 100),
    starts_at TEXT NOT NULL,
    ends_at TEXT,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'paused', 'completed', 'cancelled')),
    created_at TEXT NOT NULL
);

CREATE INDEX idx_release_rollouts_release ON release_rollouts(release_id);

------------------------------------------------------------------------
-- Administration
------------------------------------------------------------------------

CREATE TABLE admin_users (
    id TEXT PRIMARY KEY NOT NULL,
    email TEXT NOT NULL COLLATE NOCASE,
    password_hash TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'disabled', 'locked')),
    mfa_enabled INTEGER NOT NULL DEFAULT 0 CHECK (mfa_enabled IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (email)
);

CREATE TABLE admin_roles (
    id TEXT PRIMARY KEY NOT NULL,
    role_code TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (role_code)
);

CREATE TABLE admin_permissions (
    id TEXT PRIMARY KEY NOT NULL,
    permission_code TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (permission_code)
);

CREATE TABLE admin_user_roles (
    admin_user_id TEXT NOT NULL REFERENCES admin_users(id),
    admin_role_id TEXT NOT NULL REFERENCES admin_roles(id),
    assigned_at TEXT NOT NULL,
    PRIMARY KEY (admin_user_id, admin_role_id)
);

CREATE TABLE admin_role_permissions (
    admin_role_id TEXT NOT NULL REFERENCES admin_roles(id),
    admin_permission_id TEXT NOT NULL REFERENCES admin_permissions(id),
    granted_at TEXT NOT NULL,
    PRIMARY KEY (admin_role_id, admin_permission_id)
);

CREATE TABLE admin_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    admin_user_id TEXT NOT NULL REFERENCES admin_users(id),
    session_token_hash TEXT NOT NULL,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    revoked_at TEXT,
    last_seen_at TEXT,
    UNIQUE (session_token_hash)
);

CREATE INDEX idx_admin_sessions_user ON admin_sessions(admin_user_id);
CREATE INDEX idx_admin_sessions_expires ON admin_sessions(expires_at);

CREATE TABLE audit_logs (
    id TEXT PRIMARY KEY NOT NULL,
    admin_user_id TEXT REFERENCES admin_users(id),
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT,
    request_id TEXT,
    before_json TEXT,
    after_json TEXT,
    ip_metadata TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_audit_logs_created ON audit_logs(created_at);
CREATE INDEX idx_audit_logs_entity ON audit_logs(entity_type, entity_id);
CREATE INDEX idx_audit_logs_admin ON audit_logs(admin_user_id);

------------------------------------------------------------------------
-- Signing key metadata (public material only)
------------------------------------------------------------------------

CREATE TABLE signing_key_metadata (
    id TEXT PRIMARY KEY NOT NULL,
    key_id TEXT NOT NULL,
    algorithm TEXT NOT NULL DEFAULT 'Ed25519',
    public_key TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'retired', 'compromised')),
    valid_from TEXT NOT NULL,
    valid_until TEXT,
    created_at TEXT NOT NULL,
    retired_at TEXT,
    UNIQUE (key_id)
);

CREATE INDEX idx_signing_key_metadata_status ON signing_key_metadata(status);
