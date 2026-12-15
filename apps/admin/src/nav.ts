import type { ComponentType } from 'react'
import {
  IconAudit,
  IconBook,
  IconBox,
  IconCode,
  IconDashboard,
  IconDevice,
  IconDiag,
  IconHelp,
  IconIo,
  IconKey,
  IconList,
  IconRelease,
  IconServer,
  IconShield,
  IconStorage,
  IconSystem,
  IconTable,
  IconUpload,
  IconUser,
  IconUsers,
} from './icons'

export type NavIcon = ComponentType<{ size?: number; className?: string }>

export type NavItem = {
  to: string
  label: string
  icon: NavIcon
}

export type NavGroup = {
  id: string
  label: string
  icon?: NavIcon
  /** When true, group starts expanded. */
  defaultOpen?: boolean
  items: NavItem[]
}

/** Top-level standalone links (Cartapel Dashboard / Audit pattern). */
export const NAV_TOP: NavItem[] = [
  { to: '/', label: 'Dashboard', icon: IconDashboard },
]

/** Foldable sidebar groups. */
export const NAV_GROUPS: NavGroup[] = [
  {
    id: 'licensing',
    label: 'Licensing',
    icon: IconUsers,
    /** Only one group starts open; accordion keeps a single expansion. */
    defaultOpen: true,
    items: [
      { to: '/products', label: 'Products', icon: IconBox },
      { to: '/platforms', label: 'Platforms', icon: IconDevice },
      { to: '/plans', label: 'License plans', icon: IconList },
      { to: '/customers', label: 'Customers', icon: IconUsers },
      { to: '/licenses', label: 'Licenses', icon: IconKey },
      { to: '/activations', label: 'Activations', icon: IconDevice },
    ],
  },
  {
    id: 'releases',
    label: 'Releases',
    icon: IconRelease,
    items: [
      { to: '/uploads', label: 'Uploads', icon: IconUpload },
      { to: '/channels', label: 'Channels', icon: IconTable },
      { to: '/releases', label: 'Releases', icon: IconRelease },
      { to: '/update-results', label: 'Update results', icon: IconDiag },
      { to: '/signing-keys', label: 'Signing keys', icon: IconShield },
    ],
  },
  {
    id: 'developers',
    label: 'Developers',
    icon: IconCode,
    items: [{ to: '/sdks', label: 'SDK downloads', icon: IconCode }],
  },
  {
    id: 'system',
    label: 'System',
    icon: IconSystem,
    items: [
      { to: '/system/server', label: 'Server', icon: IconServer },
      { to: '/system/storage', label: 'Storage', icon: IconStorage },
      { to: '/system/data-io', label: 'Data I/O', icon: IconIo },
      { to: '/system/diagnostics', label: 'Diagnostic Log', icon: IconDiag },
    ],
  },
  {
    id: 'help',
    label: 'Help',
    icon: IconHelp,
    items: [
      { to: '/help', label: 'Help home', icon: IconHelp },
      { to: '/help/integration', label: 'Integration guide', icon: IconBook },
      { to: '/help/mobile', label: 'Mobile licensing', icon: IconBook },
      { to: '/help/admin-panel', label: 'Panel user guide', icon: IconList },
      { to: '/help/changelog', label: 'Version & changelog', icon: IconTable },
    ],
  },
  {
    id: 'account',
    label: 'Account',
    icon: IconUser,
    items: [
      { to: '/account', label: 'Password & MFA', icon: IconUser },
      { to: '/administrators', label: 'Administrators', icon: IconShield },
    ],
  },
]

/** Bottom standalone links (after divider). */
export const NAV_BOTTOM: NavItem[] = [
  { to: '/audit', label: 'Audit log', icon: IconAudit },
]

const ALL_ITEMS: NavItem[] = [
  ...NAV_TOP,
  ...NAV_GROUPS.flatMap((g) => g.items),
  ...NAV_BOTTOM,
]

const TITLE_ALIASES: Record<string, string> = {
  '/help/integration': 'Integration guide',
  '/help/admin-panel': 'Panel user guide',
  '/help/changelog': 'Version & changelog',
}

export function titleForPath(pathname: string): string {
  if (TITLE_ALIASES[pathname]) return TITLE_ALIASES[pathname]
  for (const item of ALL_ITEMS) {
    if (item.to === pathname) return item.label
  }
  return 'Softmanager'
}

function itemMatches(item: NavItem, f: string): boolean {
  return item.label.toLowerCase().includes(f) || item.to.toLowerCase().includes(f)
}

export function filterNav(
  filter: string,
): { top: NavItem[]; groups: NavGroup[]; bottom: NavItem[] } {
  const f = filter.trim().toLowerCase()
  if (!f) return { top: NAV_TOP, groups: NAV_GROUPS, bottom: NAV_BOTTOM }
  return {
    top: NAV_TOP.filter((item) => itemMatches(item, f)),
    groups: NAV_GROUPS.map((g) => {
      const items = g.items.filter(
        (item) => itemMatches(item, f) || g.label.toLowerCase().includes(f),
      )
      return { ...g, items }
    }).filter((g) => g.items.length > 0),
    bottom: NAV_BOTTOM.filter((item) => itemMatches(item, f)),
  }
}

export function groupContainsPath(group: NavGroup, pathname: string): boolean {
  return group.items.some((item) =>
    item.to === '/' ? pathname === '/' : pathname === item.to || pathname.startsWith(`${item.to}/`),
  )
}

export function initialsFromId(id: string): string {
  const parts = id.replace(/[@._-]+/g, ' ').trim().split(/\s+/)
  if (parts.length >= 2) return (parts[0]![0]! + parts[1]![0]!).toUpperCase()
  return id.slice(0, 2).toUpperCase()
}

/** Breadcrumb segments for the current path: [group, page]. */
export function crumbsForPath(pathname: string): string[] {
  for (const item of NAV_TOP) {
    if (item.to === pathname) return [item.label]
  }
  for (const g of NAV_GROUPS) {
    for (const item of g.items) {
      if (
        item.to === pathname ||
        (item.to !== '/' && pathname.startsWith(`${item.to}/`))
      ) {
        return [g.label, TITLE_ALIASES[pathname] ?? item.label]
      }
    }
  }
  for (const item of NAV_BOTTOM) {
    if (item.to === pathname) return [item.label]
  }
  return ['Softmanager']
}
