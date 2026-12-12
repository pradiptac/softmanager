# Admin UI audit + Cartapel adoption (Phase 22)

## Softmanager admin today

| Area | Finding |
| --- | --- |
| Layout | Single-page scroll of all sections; no sidebar or routing |
| Auth | Login + MFA verify/setup/confirm present; weak discovery |
| Ops | Analytics strip + audit list exist but compete with CRUD |
| Navigation | None — operators hunt vertically |
| Design | Light custom CSS; not aligned with a known admin chrome |
| Stack | Vite + React 19; talks to Softmanager Worker REST only |

## Cartapel ([De-Rus/cartapel](https://github.com/De-Rus/cartapel))

Cartapel is a **Rust binary** that introspects **Postgres / MySQL / MariaDB** (ClickHouse read-only), generates CRUD from schema, and embeds a TypeScript SPA (`ui/`) with:

- Grouped **sidebar** navigation (`Shell.tsx`, `lib/nav.ts`)
- **Dashboard** grids of stat tiles / charts (`pages/Dashboard.tsx`)
- Table lists, detail pages, audit timeline, command palette
- HCL config-as-code for screens and permissions

## Fit decision

Softmanager’s metadata lives in **Cloudflare D1** behind a **versioned REST API** with licensing/update semantics that are not generic table CRUD. Running Cartapel as the Softmanager control plane would require a parallel Postgres mirror and would bypass Softmanager auth, leases, and R2 workflows.

**Adopted:** Cartapel’s **admin chrome** (sidebar groups, dashboard tiles, dense dark shell, active-nav accent) rebuilt against Softmanager’s existing API.

**Not adopted:** Cartapel binary, DB introspection, HCL screens, or swapping Softmanager auth for Cartapel sessions.

## Menu map (Cartapel-style groups)

| Group | Items |
| --- | --- |
| Overview | Dashboard |
| Licensing | Products, Customers, Licenses, Activations |
| Releases | Uploads, Releases, Signing keys |
| Operations | Audit |
| Account | MFA / session (user menu) |
