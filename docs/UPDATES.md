# Update authorization and full downloads (Phase 12)

## Flow

1. Client `POST /api/v1/updates/check` with `activation_id`, product, version, platform, architecture, channel.
2. Worker resolves the activation, license, and update entitlement (never trusts a client-supplied license id).
3. Worker selects the newest **published** release that matches product/platform/architecture/channel, is newer than current, passes rollout %, and satisfies update-entitlement when required.
4. Response includes signed manifest metadata (`UpdateManifestRef`) when an update is available.
5. Client `POST /api/v1/updates/download-authorize` with `activation_id` + `release_file_id` only (never an R2 object key).
6. Worker re-checks entitlement and returns a short-lived URL:
   - **Presigned GET** when `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY` / `R2_ACCOUNT_ID` are set.
   - **Worker token** otherwise: `GET /api/v1/updates/download/:token` streams via the R2 binding (PoC; prefer presign for large installers).

## Denial cases

Expired/invalid license, inactive activation, missing/expired update entitlement, wrong product/platform/architecture/channel, yanked release, rollout exclusion, unknown `release_file_id`, expired download token.

## Immutability

Only published releases are client-visible. Object keys are server-resolved from `release_files`.
