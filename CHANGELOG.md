# Changelog

All notable Softmanager platform releases are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.1.0] — 2026-12-12

Operator admin surfaces for catalog templates and RBAC.

### Added

- License plans API + admin table (`/plans`) with license model and default limits
- Product platforms API + admin table (`/platforms`) for OS/architecture matrix
- Release channel create API + admin table (`/channels`)
- Administrators API + admin table (`/administrators`): create, role assign, enable/disable
- `/api/v1/admin/auth/me` write capability flags for products, releases, and admins

## [1.0.0] — 2026-12-12

First production-capable control-plane release for licensing, activations, leases, and update delivery on Cloudflare Workers + D1 + R2.

### Added

- Cartapel-style admin shell with filterable sidebar, icons, foldable groups, rail collapse, and analytics dashboard
- Resource tables with search, filter, columns, export/import, customize, selection, badges, and pagination (`25/50/100/200`)
- System menu: Server (health/performance/suggestions), Storage usage, Data I/O, and Diagnostic Log
- Administrator password change, forgot-password, and token reset flows
- SDK download page with ZIP archives for Rust, Go, C#, C++, and shared test vectors
- Help section: Advanced Software Integration Guide and Advanced Panel User Guide
- Platform version badge in the admin chrome

### Included from earlier phases (0–23)

- Cloudflare Rust Workers API with portable business logic crates
- D1 schema for products, customers, licenses, activations, releases, audit
- Admin auth (sessions, RBAC, TOTP MFA)
- Licensing engine (issue / suspend / resume / revoke / renew)
- Device activation + validation with seat limits
- Ed25519 cryptographic leases and public key publication
- R2 artifact upload, release management, signed manifests
- Update check / download authorization / differential patches (`sm-delta-v1`)
- Client SDKs: Rust, Go, C#, C++
- Updater staging / verify / apply / rollback
- Analytics summary, audit trail export, production domains on `iotware.store`

## [0.1.0] — 2026-12-11

Initial monorepo foundation and Cloudflare compatibility PoC.
