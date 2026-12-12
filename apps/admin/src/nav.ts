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
    label: 'Account',
    items: [{ to: '/account', label: 'Password & MFA' }],
  },
]

export function titleForPath(pathname: string): string {
  for (const g of NAV_GROUPS) {
    for (const item of g.items) {
      if (item.to === pathname) return item.label
    }
  }
  return 'Softmanager'
}
