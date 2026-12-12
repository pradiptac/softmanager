# Release management (Phase 11)

## Lifecycle

| DB status | Meaning |
| --- | --- |
| `draft` | Editable; attach verified uploads; sign manifest (`validated_at` set) |
| `published` | Client-visible; files/object keys immutable |
| `yanked` | Disabled / withdrawn from clients |
| `archived` | Rolled back / historical |

Validate = sign canonical JSON manifest (Ed25519) and store in R2 under `manifests/…`. Publish requires a signed manifest.

## Admin API

- `GET/POST /api/v1/admin/releases`
- `POST /api/v1/admin/releases/:id/files` — attach **verified** upload
- `POST …/validate` · `…/publish` · `…/disable` · `…/rollback`
- `GET /api/v1/admin/channels`

Permission: `releases.write` (super_admin / release_manager).
