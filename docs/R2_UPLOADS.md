# R2 artifact uploads (Phase 10)

## Flow

1. Admin calls `POST /api/v1/admin/uploads/authorize` with `product_id`, `file_name`, `content_type`, optional `expected_size` / `expected_sha256`.
2. Server generates `object_key` (`artifacts/{PRODUCT}/{upload_id}/{safe_name}`) — clients never choose keys.
3. Upload bytes:
   - **Presigned mode** (when `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_ACCOUNT_ID` are set): `PUT` directly to the returned `upload_url`.
   - **Worker mode** (default for PoC without S3 API tokens): `PUT /api/v1/admin/uploads/{id}/content` with `Authorization: Bearer {upload_token}` (size capped at 100 MiB).
4. Admin calls `POST /api/v1/admin/uploads/{id}/complete` — Worker verifies object existence via the R2 binding, recomputes SHA-256, checks size/checksum, marks `verified`.

Unverified objects are never treated as published release files (Phase 11 attaches verified uploads to releases).

## Secrets

| Name | Purpose |
| --- | --- |
| `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY` | S3 API tokens for SigV4 presign (optional) |
| `R2_ACCOUNT_ID` | Cloudflare account id for `*.r2.cloudflarestorage.com` |
| `R2_BUCKET_NAME` | Bucket name (defaults to `softmanager-poc-artifacts`) |

Never put R2 secrets in the admin SPA.

## CORS (presigned browser PUT)

On the R2 bucket, allow the admin origin:

- Methods: `PUT`, `GET`, `HEAD`
- Headers: `Content-Type`, `Authorization` (if used)
- Max age: short (e.g. 3600)

Worker-mode uploads same-origin to the API host and do not need R2 CORS.

## Orphans

Pending/uploaded sessions past `expires_at` are marked `orphaned` on list. Operators can delete corresponding R2 keys out-of-band; automated GC can follow.

## Threat notes

- Authorization is short-lived; tokens are hashed at rest.
- Complete always re-hashes via the Worker binding — client-supplied digests are not trusted alone.
- Worker-mode still proxies bytes (interim). Prefer presign for large installers once S3 API credentials are provisioned.
