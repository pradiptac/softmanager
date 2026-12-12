# Database schema

SQLite-compatible D1 schema. All changes go through [`database/migrations/`](../database/migrations/).

## Conventions

| Topic | Choice |
| --- | --- |
| Primary keys | Opaque UUID strings (`TEXT`) |
| Timestamps | UTC ISO-8601 text, e.g. `2026-03-11T18:00:00.000Z` |
| Booleans | `INTEGER` 0/1 |
| JSON blobs | `TEXT` columns (`*_json`) |
| License secrets | `license_key_hash` + `license_key_hint` only — never plaintext |
| Signing secrets | Public key in `signing_key_metadata` only — never private keys |

Foreign keys: migrations emit `PRAGMA foreign_keys = ON`. Application connections must keep FKs enabled.

## Migrations

| File | Purpose |
| --- | --- |
| `0001_poc_kv.sql` | Phase 0 feasibility table (`poc_kv`) |
| `0002_core_schema.sql` | Full Phase 2 domain schema |
| `0003_admin_auth_extensions.sql` | MFA secret column, password reset tokens, login_attempts |
| `0004_activation_attempts.sql` | Failed/successful client activation attempt log for rate limiting |
| `0005_artifact_uploads.sql` | Pending R2 artifact upload sessions (server-generated keys) |

Apply:

```bash
cd apps/api-worker
npx wrangler d1 migrations apply softmanager-poc --local
# remote:
npx wrangler d1 migrations apply softmanager-poc --remote
```

Test locally:

```bash
./scripts/test-migrations.sh
```

Seed (dev fake data only):

```bash
npx wrangler d1 execute softmanager-poc --local --file ../../database/seeds/dev_seed.sql
```

## Entity map

```text
products ──┬── product_platforms
           ├── license_plans
           ├── licenses ──┬── license_entitlements
           │              ├── update_entitlements
           │              ├── license_activations ── license_events
           │              └── license_events
           ├── release_channels ── releases ──┬── release_files
           │                                  ├── release_deltas
           │                                  └── release_rollouts
customers ─┘

admin_users ── admin_user_roles ── admin_roles ── admin_role_permissions ── admin_permissions
admin_users ── admin_sessions
admin_users ── audit_logs

signing_key_metadata
```

## Status vocabularies (CHECK)

- Products/customers/channels: `active | inactive | archived`
- Licenses: `draft | active | suspended | expired | revoked | renewed`
- Update entitlements: `active | expired | suspended | revoked`
- Activations: `active | deactivated | superseded`
- Releases: `draft | published | yanked | archived`

## Activation concurrency

Partial unique index:

```sql
UNIQUE (license_id, device_id) WHERE status = 'active'
```

Seat-limit races are enforced in application transactions in Phase 7; this index is the final guard against duplicate active devices.

## Security notes

- No plaintext license keys in any column.
- No private signing keys in D1.
- Audit logs must not store passwords, session tokens, or full sensitive bodies.
