-- Development seed data only. Fake entities — never production customers.
-- Assumes 0002_core_schema has been applied. Idempotent via fixed UUIDs.

PRAGMA foreign_keys = ON;

INSERT OR IGNORE INTO products (id, product_code, name, description, status, created_at, updated_at)
VALUES
  ('11111111-1111-1111-1111-111111111101', 'REMOTEDESK', 'RemoteDesk', 'Remote desktop product (seed)', 'active', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z'),
  ('11111111-1111-1111-1111-111111111102', 'LEADDESK', 'LeadDesk', 'Lead management product (seed)', 'active', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO product_platforms (id, product_id, os, architecture, installer_type, is_supported, created_at)
VALUES
  ('22222222-2222-2222-2222-222222222201', '11111111-1111-1111-1111-111111111101', 'windows', 'x86_64', 'msi', 1, '2026-01-01T00:00:00.000Z'),
  ('22222222-2222-2222-2222-222222222202', '11111111-1111-1111-1111-111111111101', 'windows', 'arm64', 'msi', 1, '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO customers (id, customer_code, company_name, contact_name, email, status, notes, created_at, updated_at)
VALUES
  ('33333333-3333-3333-3333-333333333301', 'ACME', 'Acme Demo Co', 'Ada Demo', 'ada@example.test', 'active', 'Seed customer', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO license_plans (id, product_id, name, license_model, default_activation_limit, default_duration_days, configuration_json, status, created_at, updated_at)
VALUES
  ('44444444-4444-4444-4444-444444444401', '11111111-1111-1111-1111-111111111101', 'Perpetual + 1y updates', 'lifetime_usage_expiring_updates', 3, NULL, '{"updates_days":365}', 'active', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z');

-- license_key_hash is a fake verifier (NOT a real keyed hash of a live key).
INSERT OR IGNORE INTO licenses (
  id, license_key_hash, license_key_hint, customer_id, product_id, license_plan_id,
  license_type, status, issued_at, starts_at, expires_at, activation_limit, created_at, updated_at
) VALUES (
  '55555555-5555-5555-5555-555555555501',
  'seed_hash_not_for_production_0001',
  'RD-****-DEMO',
  '33333333-3333-3333-3333-333333333301',
  '11111111-1111-1111-1111-111111111101',
  '44444444-4444-4444-4444-444444444401',
  'lifetime_usage_expiring_updates',
  'active',
  '2026-01-01T00:00:00.000Z',
  '2026-01-01T00:00:00.000Z',
  NULL,
  3,
  '2026-01-01T00:00:00.000Z',
  '2026-01-01T00:00:00.000Z'
);

INSERT OR IGNORE INTO update_entitlements (id, license_id, starts_at, ends_at, allowed_channels_json, status, created_at, updated_at)
VALUES (
  '66666666-6666-6666-6666-666666666601',
  '55555555-5555-5555-5555-555555555501',
  '2026-01-01T00:00:00.000Z',
  '2027-01-01T00:00:00.000Z',
  '["stable","beta"]',
  'active',
  '2026-01-01T00:00:00.000Z',
  '2026-01-01T00:00:00.000Z'
);

INSERT OR IGNORE INTO release_channels (id, product_id, channel_code, name, status, created_at)
VALUES
  ('77777777-7777-7777-7777-777777777701', '11111111-1111-1111-1111-111111111101', 'stable', 'Stable', 'active', '2026-01-01T00:00:00.000Z'),
  ('77777777-7777-7777-7777-777777777702', '11111111-1111-1111-1111-111111111101', 'beta', 'Beta', 'active', '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO admin_roles (id, role_code, name, description, created_at)
VALUES
  ('88888888-8888-8888-8888-888888888801', 'super_admin', 'Super Administrator', 'Full access', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888802', 'license_admin', 'License Administrator', 'Licenses & customers', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888803', 'release_manager', 'Release Manager', 'Releases & artifacts', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888804', 'support_operator', 'Support Operator', 'Support operations', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888805', 'auditor', 'Read-only Auditor', 'Read-only audit access', '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO admin_permissions (id, permission_code, name, description, created_at)
VALUES
  ('99999999-9999-9999-9999-999999999901', 'products.read', 'Read products', NULL, '2026-01-01T00:00:00.000Z'),
  ('99999999-9999-9999-9999-999999999902', 'products.write', 'Write products', NULL, '2026-01-01T00:00:00.000Z'),
  ('99999999-9999-9999-9999-999999999903', 'licenses.read', 'Read licenses', NULL, '2026-01-01T00:00:00.000Z'),
  ('99999999-9999-9999-9999-999999999904', 'licenses.write', 'Write licenses', NULL, '2026-01-01T00:00:00.000Z'),
  ('99999999-9999-9999-9999-999999999905', 'releases.write', 'Write releases', NULL, '2026-01-01T00:00:00.000Z');

-- Dev-only password: ChangeMe-Dev-Only!  (Argon2id). Never use in production.
INSERT OR IGNORE INTO admin_users (id, email, password_hash, status, mfa_enabled, created_at, updated_at)
VALUES (
  'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa1',
  'admin@example.test',
  '$argon2id$v=19$m=19456,t=2,p=1$3NHf+P1ectzIA9EnSvn3gA$ehMB3K8mYW3EjSaN5nIzc8ymXbFdvGEN4Tds62oV3tM',
  'active',
  0,
  '2026-01-01T00:00:00.000Z',
  '2026-01-01T00:00:00.000Z'
);

INSERT OR IGNORE INTO admin_permissions (id, permission_code, name, description, created_at)
VALUES
  ('99999999-9999-9999-9999-999999999906', 'admins.write', 'Manage administrators', NULL, '2026-01-01T00:00:00.000Z'),
  ('99999999-9999-9999-9999-999999999907', 'audit.read', 'Read audit logs', NULL, '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO admin_role_permissions (admin_role_id, admin_permission_id, granted_at)
VALUES
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999901', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999902', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999903', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999904', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999905', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999906', '2026-01-01T00:00:00.000Z'),
  ('88888888-8888-8888-8888-888888888801', '99999999-9999-9999-9999-999999999907', '2026-01-01T00:00:00.000Z');

INSERT OR IGNORE INTO admin_user_roles (admin_user_id, admin_role_id, assigned_at)
VALUES (
  'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa1',
  '88888888-8888-8888-8888-888888888801',
  '2026-01-01T00:00:00.000Z'
);

INSERT OR IGNORE INTO signing_key_metadata (id, key_id, algorithm, public_key, status, valid_from, created_at)
VALUES (
  'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbb1',
  'lease-signing-dev-1',
  'Ed25519',
  -- Public key for LEASE_SIGNING_SEED=01..01 (dev only).
  '8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c',
  'active',
  '2026-01-01T00:00:00.000Z',
  '2026-01-01T00:00:00.000Z'
);
