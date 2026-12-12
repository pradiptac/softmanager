export type NavItem = { to: string; label: string }
export type NavGroup = { label: string; items: NavItem[] }

/** Cartapel-style grouped sidebar for Softmanager domains. */
export const NAV_GROUPS: NavGroup[] = [
  {
    label: 'Overview',
    items: [{ to: '/', label: 'Dashboard' }],
  },
  {
    label: 'Licensing',
    items: [
      { to: '/products', label: 'Products' },
      { to: '/customers', label: 'Customers' },
      { to: '/licenses', label: 'Licenses' },
      { to: '/activations', label: 'Activations' },
    ],
  },
  {
    label: 'Releases',
    items: [
      { to: '/uploads', label: 'Uploads' },
      { to: '/releases', label: 'Releases' },
      { to: '/signing-keys', label: 'Signing keys' },
    ],
  },
  {
    label: 'Developers',
    items: [{ to: '/sdks', label: 'SDK downloads' }],
  },
  {
    label: 'Operations',
    items: [{ to: '/audit', label: 'Audit' }],
  },
  {
    label: 'Help',
    items: [
      { to: '/help', label: 'Help home' },
      { to: '/help/integration', label: 'Integration guide' },
      { to: '/help/admin-panel', label: 'Panel user guide' },
      { to: '/help/changelog', label: 'Version & changelog' },
    ],
  },
  {
    label: 'Account',
    items: [{ to: '/account', label: 'Password & MFA' }],
  },
]

const TITLE_ALIASES: Record<string, string> = {
  '/help/integration': 'Integration guide',
  '/help/admin-panel': 'Panel user guide',
  '/help/changelog': 'Version & changelog',
}

export function titleForPath(pathname: string): string {
  if (TITLE_ALIASES[pathname]) return TITLE_ALIASES[pathname]
  for (const g of NAV_GROUPS) {
    for (const item of g.items) {
      if (item.to === pathname) return item.label
    }
  }
  return 'Softmanager'
}
