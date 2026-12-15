# R2 artifact uploads (Phase 10)

## Flow

1. Admin calls `POST /api/v1/admin/uploads/authorize` with `product_id`, `file_name`, `content_type`, optional `expected_size` / `expected_sha256`.
2. Server generates `object_key` (`artifacts/{PRODUCT}/{upload_id}/{safe_name}`) — clients never choose keys.
3. Upload bytes:
   - **Presigned mode** (when `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_ACCOUNT_ID` are set): `PUT` directly to the returned `upload_url` (up to 5 GiB). Requires R2 bucket CORS for the admin origin.
   - **Worker mode** (no S3 API tokens): `PUT /api/v1/admin/uploads/{id}/content` with `Authorization: Bearer {upload_token}` (hard-capped at **100 MiB** — too small for most installers).
4. Admin calls `POST /api/v1/admin/uploads/{id}/complete` — Worker verifies object existence via the R2 binding, recomputes SHA-256, checks size/checksum, marks `verified`. Authorize/complete require `releases.write`.

Unverified objects are never treated as published release files (Phase 11 attaches verified uploads to releases).

## Secrets

| Name | Purpose |
| --- | --- |
| `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY` | S3 API tokens for SigV4 presign (optional) |
| `R2_ACCOUNT_ID` | Cloudflare account id for `*.r2.cloudflarestorage.com` |
| `R2_BUCKET_NAME` | Bucket name (defaults to `softmanager-poc-artifacts`) |

Never put R2 secrets in the admin SPA.

## CORS (presigned browser PUT)

**Required.** Without bucket CORS, the admin SPA’s direct `PUT` to `*.r2.cloudflarestorage.com` stalls or fails with a network error (the authorize step still succeeds).

On each artifacts bucket, allow the matching admin origin:

- Methods: `PUT`, `GET`, `HEAD`
- Headers: `content-type`
- Max age: short (e.g. 3600)

Example (`wrangler r2 bucket cors set <bucket> --file cors.json`):

```json
{
  "rules": [
    {
      "allowed": {
        "origins": ["https://admin.iotware.store"],
        "methods": ["GET", "PUT", "HEAD"],
        "headers": ["content-type"]
      },
      "exposeHeaders": ["ETag", "etag"],
      "maxAgeSeconds": 3600
    }
  ]
}
```

Staging uses `https://admin-staging.iotware.store` against `softmanager-staging-artifacts`.

Worker-mode uploads same-origin to the API host and do not need R2 CORS.

`complete` stream-hashes the R2 object (does not buffer the full installer in Worker memory).

## Orphans

Pending/uploaded sessions past `expires_at` are marked `orphaned` when the uploads list is loaded.
`expires_at` is stored as ISO-8601 (legacy rows may still be epoch-millis; both are handled).

Cleanup in admin **Uploads**:

- Select rows → **Delete selected**, or **Purge all stale**
- API: `POST /api/v1/admin/uploads/purge` with `{ "ids": ["…"] }` or `{ "all_stale": true }`
  (`releases.write`). Deletes D1 rows and best-effort R2 objects.

## Threat notes

- Authorization is short-lived; tokens are hashed at rest.
- Complete always re-hashes via the Worker binding — client-supplied digests are not trusted alone.
- Worker-mode still proxies bytes (interim). Prefer presign for large installers once S3 API credentials are provisioned.
