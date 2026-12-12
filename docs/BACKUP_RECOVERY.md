# Backup and recovery

## What to back up

| Asset | Method | Cadence |
| --- | --- | --- |
| D1 metadata | `wrangler d1 export <db> --remote --output=backup.sql` (or Cloudflare dashboard export / Time Travel if plan supports it) | Daily + pre-migration |
| R2 artifacts | Object Versioning / periodic `rclone`/S3 sync to a second account bucket | Continuous + weekly verify |
| Worker secrets | Offline sealed store (1Password/Vault); **never** commit | On change |
| Signing public keys | Already in D1 `signing_key_metadata`; export with D1 | With D1 |
| Admin SPA build | Rebuild from git tag | N/A |

## Recovery procedures

### D1 restore

1. Freeze writes (disable Worker route or scale to maintenance page).
2. Create a new D1 database or clear the damaged one per Cloudflare guidance.
3. Import backup SQL / restore from Time Travel point-in-time.
4. Re-bind `database_id` in wrangler if a new DB was created; redeploy Worker.
5. Run `wrangler d1 migrations apply` only if restoring a pre-migration snapshot that still needs forward migrations.
6. Smoke: `/health`, admin login, license validate, update check.

### R2 restore

1. Re-sync objects from the backup bucket into the production bucket.
2. Verify a sample of `release_files.object_key` with SHA-256.
3. Re-authorize a download for a known activation.

### Signing key compromise

1. Rotate `LEASE_SIGNING_SEED` in Worker secrets.
2. Publish new public key via admin signing-keys publish.
3. Retire old `key_id`.
4. Force clients to refresh `/api/v1/keys/lease` (offline leases with old key remain valid until expiry).

### Worker rollback

Redeploy the previous known-good Worker version from CI artifact / git tag:

```bash
git checkout <release-tag>
cd apps/api-worker && npx wrangler deploy --env production
```

## Restore drill

Run a restore drill on **staging** at least once before production cutover. Record date, backup ID, RTO/RPO observed. Until a drill is logged, backup readiness remains incomplete.

### Logged drill — 2026-12-12

| Field | Value |
| --- | --- |
| Env | staging (`softmanager-staging`) |
| Method | `wrangler d1 export softmanager-staging --env staging --remote` |
| Result | Export succeeded; SQL contained `admin_users`, `licenses`, `releases` |
| Size / SHA-256 | 16748 bytes / `23dfbcb4da637cdf86eaae513b65ea9f698714914bcec734f9af662c7782dcb8` |
| Notes | Dump not committed. Full import-into-new-DB drill still recommended before relying on RTO numbers. |
