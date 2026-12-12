/** Softmanager platform release metadata shown in the admin UI. Keep in sync with /VERSION and /CHANGELOG.md. */

export const PLATFORM_VERSION = '1.1.0'
export const PLATFORM_CODENAME = 'Softmanager'
export const RELEASE_DATE = '2026-12-12'

export type ChangelogEntry = {
  version: string
  date: string
  summary: string
  highlights: string[]
}

export const CHANGELOG: ChangelogEntry[] = [
  {
    version: '1.1.0',
    date: '2026-12-12',
    summary:
      'Operator admin surfaces for license plans, product platforms, release channels, and administrator RBAC.',
    highlights: [
      'License plans: list/create with model, seat, and duration defaults',
      'Product platforms: OS/architecture matrix management',
      'Release channels: create stable/beta/nightly (and custom) channels',
      'Administrators: invite, assign roles, enable/disable (super_admin)',
      'Session /me flags for products, releases, and admins write gates',
    ],
  },
  {
    version: '1.0.0',
    date: '2026-12-12',
    summary:
      'First production-capable control plane for licensing, activations, leases, and update delivery.',
    highlights: [
      'Cartapel-style sidebar: filter, icons, foldable groups, rail collapse',
      'Cartapel-style resource tables with toolbar, badges, and pagination',
      'System pages: Server health, Storage usage, Data I/O, Diagnostic Log',
      'Password change and forgot/reset flows',
      'SDK ZIP downloads (Rust, Go, C#, C++)',
      'Help guides for integration and admin panel use',
      'Workers + D1 + R2 stack on iotware.store',
    ],
  },
  {
    version: '0.1.0',
    date: '2026-12-11',
    summary: 'Monorepo foundation and Cloudflare Workers compatibility PoC.',
    highlights: [
      'workers-rs API Worker scaffold',
      'Portable crates layout',
      'Dev seed and migration tooling',
    ],
  },
]
