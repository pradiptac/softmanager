# Updater and rollback (Phase 16)

Opaque installer model: a single binary artifact per platform/arch.

## Process split

`softmanager-updater` runs as a **separate process**. It never executes downloaded bytes as shell/commands. Apply is file replace + hash verification only.

## Flow

1. Client/SDK stages artifact under a staging directory (resumable writes supported in `updater-core`).
2. Verify signed manifest metadata is present and trusted.
3. Verify artifact SHA-256 (and patch base hash for differentials).
4. Backup current install → atomic replace.
5. Health check (file presence/size for opaque installers).
6. On health failure → restore backup (rollback).
7. Report result via `POST /api/v1/client/update-result`.

## Path allowlist

`install_path` must remain under a configured `allowed_root`. Arbitrary installer paths from untrusted local peers are rejected.

## Local IPC

Phase 16 ships a file-based request JSON contract (`softmanager-updater apply --request`). A tighter Unix-socket IPC can wrap the same allowlisted apply API later without changing core rules.

```bash
cargo run -p updater -- apply --request /path/to/request.json
```
