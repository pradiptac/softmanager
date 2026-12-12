# Advanced Panel User Guide

Operator guide for the Softmanager admin console (`admin.iotware.store` / staging).

## Sign-in & security

- Use your admin email + password. Privileged roles may require MFA (TOTP).
- **Forgot password** from the login screen issues a one-time reset (shown in-browser until email delivery is configured).
- **Account → Change password** rotates the password and signs out other sessions.
- **Account → MFA** enrolls TOTP when required (`REQUIRE_ADMIN_MFA`).

## Navigation

| Group | Screens |
| --- | --- |
| Overview | Dashboard — health + 24h analytics tiles |
| Licensing | Products, Customers, Licenses, Activations |
| Releases | Uploads, Releases, Signing keys |
| Developers | SDK downloads |
| Operations | Audit trail / export |
| Help | Integration guide, Panel guide, Version & changelog |
| Account | Password & MFA |

## Daily workflows

### Onboard a product line

1. **Products** → create with unique `product_code` and name.
2. **Customers** → create company records.
3. **Licenses** → issue for customer + product + type. Copy the key immediately.
4. Suspend / resume / renew / revoke from the license row actions as needed.

### Manage devices

1. **Activations** → filter by license.
2. Deactivate seats that should no longer count toward the limit.

### Ship a build

1. **Uploads** → authorize + upload + verify checksum for the product.
2. **Releases** → create draft → attach verified upload id → validate (signs manifest) → publish.
3. Disable a release to stop serving it.
4. **Signing keys** → publish the active lease public key when rotating Worker secrets.

### Investigate issues

1. **Dashboard** — validation failures, downloads, uploads at a glance.
2. **Audit** — recent admin actions; export is redacted (no secrets/passwords).

## Roles (summary)

| Role | Typical access |
| --- | --- |
| `super_admin` | Full admin including admins.write |
| `license_admin` | Products/licenses + audit read |
| `release_manager` | Releases/uploads + audit read |
| `support_operator` | Read licenses / products |
| `auditor` | Read-only audit |

Server-side RBAC is authoritative; the UI only reflects capabilities from `/auth/me`.

## Environments

| Env | Admin | API |
| --- | --- | --- |
| Production | https://admin.iotware.store | https://api.iotware.store |
| Staging | https://admin-staging.iotware.store | https://api-staging.iotware.store |

Do not reuse production secrets or license keys on staging.
