import { useEffect, useMemo, useRef, useState } from 'react'
import { NavLink, Outlet, useLocation } from 'react-router-dom'
import { useAuth } from '../auth'
import { CommandPalette, GlobalSearchButton } from '../components/table'
import { IconCollapse, IconExpand, IconSearch } from '../icons'
import {
  crumbsForPath,
  filterNav,
  groupContainsPath,
  initialsFromId,
  NAV_GROUPS,
  type NavGroup,
  type NavItem,
} from '../nav'
import { PLATFORM_VERSION } from '../releaseInfo'

const SIDEBAR_KEY = 'softmanager.sidebar.collapsed'
const GROUPS_KEY = 'softmanager.sidebar.expanded'

/** Accordion: at most one group expanded. */
function accordionState(openId: string | null): Record<string, boolean> {
  const next: Record<string, boolean> = {}
  for (const g of NAV_GROUPS) next[g.id] = g.id === openId
  return next
}

function loadExpanded(): Record<string, boolean> {
  try {
    const raw = localStorage.getItem(GROUPS_KEY)
    if (raw) {
      const parsed = JSON.parse(raw) as Record<string, boolean>
      const openId = NAV_GROUPS.find((g) => parsed[g.id])?.id ?? null
      return accordionState(openId)
    }
  } catch {
    /* ignore */
  }
  const openId = NAV_GROUPS.find((g) => g.defaultOpen)?.id ?? null
  return accordionState(openId)
}

export function Shell() {
  const { me, logout } = useAuth()
  const location = useLocation()
  const [mobileOpen, setMobileOpen] = useState(false)
  const [filter, setFilter] = useState('')
  const [rail, setRail] = useState(() => localStorage.getItem(SIDEBAR_KEY) === '1')
  const [expanded, setExpanded] = useState<Record<string, boolean>>(loadExpanded)
  const [flyoutId, setFlyoutId] = useState<string | null>(null)
  const [cmdkOpen, setCmdkOpen] = useState(false)
  const flyoutLeaveTimer = useRef<number | null>(null)
  const crumbs = useMemo(() => crumbsForPath(location.pathname), [location.pathname])

  function clearFlyoutLeaveTimer() {
    if (flyoutLeaveTimer.current != null) {
      window.clearTimeout(flyoutLeaveTimer.current)
      flyoutLeaveTimer.current = null
    }
  }

  function openFlyout(id: string) {
    clearFlyoutLeaveTimer()
    setFlyoutId(id)
  }

  function scheduleCloseFlyout(id: string) {
    clearFlyoutLeaveTimer()
    // Short grace period so diagonal moves into the submenu don't dismiss it.
    flyoutLeaveTimer.current = window.setTimeout(() => {
      setFlyoutId((cur) => (cur === id ? null : cur))
      flyoutLeaveTimer.current = null
    }, 160)
  }

  useEffect(() => {
    localStorage.setItem(SIDEBAR_KEY, rail ? '1' : '0')
  }, [rail])

  useEffect(() => {
    localStorage.setItem(GROUPS_KEY, JSON.stringify(expanded))
  }, [expanded])

  useEffect(() => {
    if (!rail) {
      clearFlyoutLeaveTimer()
      setFlyoutId(null)
    }
  }, [rail])

  useEffect(() => {
    clearFlyoutLeaveTimer()
    setFlyoutId(null)
  }, [location.pathname])

  useEffect(() => () => clearFlyoutLeaveTimer(), [])

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setCmdkOpen(true)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])

  const { top, groups, bottom } = useMemo(() => filterNav(filter), [filter])
  const filtering = filter.trim().length > 0
  const empty = !top.length && !groups.length && !bottom.length

  // Keep the group for the current route open (and close the others).
  useEffect(() => {
    if (filtering || rail) return
    const match = NAV_GROUPS.find((g) => groupContainsPath(g, location.pathname))
    if (!match) return
    setExpanded((prev) => {
      if (prev[match.id] && Object.values(prev).filter(Boolean).length <= 1) return prev
      return accordionState(match.id)
    })
  }, [location.pathname, filtering, rail])

  function toggleGroup(id: string) {
    setExpanded((prev) => {
      const opening = !prev[id]
      return accordionState(opening ? id : null)
    })
  }

  function isOpen(group: NavGroup) {
    if (filtering) return true
    return !!expanded[group.id]
  }

  const userLabel = me?.email?.trim() || me?.admin_user_id || 'admin'
  const roleLabel = me?.roles?.[0]?.replace(/_/g, ' ') || (me?.can_write_licenses ? 'write' : 'read')
  const initials = initialsFromId(userLabel)

  function closeOverlays() {
    setMobileOpen(false)
    setFlyoutId(null)
  }

  function renderLink(item: NavItem, opts?: { child?: boolean; flyout?: boolean }) {
    const ItemIcon = item.icon
    return (
      <NavLink
        key={item.to}
        to={item.to}
        end={item.to === '/'}
        title={item.label}
        className={({ isActive }) =>
          [
            'nav-link',
            opts?.child ? 'child' : '',
            opts?.flyout ? 'flyout-link' : '',
            rail && !opts?.flyout ? 'rail-link' : '',
            isActive ? 'active' : '',
          ]
            .filter(Boolean)
            .join(' ')
        }
        onClick={closeOverlays}
      >
        <ItemIcon size={rail && !opts?.flyout ? 16 : 15} className="nav-ico" />
        <span className="nav-label">{item.label}</span>
      </NavLink>
    )
  }

  function renderRailGroup(group: NavGroup) {
    const GroupIcon = group.icon
    const active = groupContainsPath(group, location.pathname)
    const showFlyout = flyoutId === group.id
    return (
      <div
        key={group.id}
        className={`nav-block rail-group${active ? ' has-active' : ''}${showFlyout ? ' flyout-open' : ''}`}
        onMouseEnter={() => openFlyout(group.id)}
        onMouseLeave={() => scheduleCloseFlyout(group.id)}
      >
        <button
          type="button"
          className={`nav-group-toggle rail-link${active ? ' active' : ''}`}
          title={group.label}
          aria-expanded={showFlyout}
          aria-haspopup="menu"
        >
          {GroupIcon ? <GroupIcon size={16} className="nav-ico" /> : null}
          <span className="nav-label">{group.label}</span>
          <span className="rail-menu-caret" aria-hidden />
        </button>
        {showFlyout ? (
          <div className="nav-flyout" role="menu" aria-label={group.label}>
            <div className="nav-flyout-title">{group.label}</div>
            <div className="nav-flyout-items">
              {group.items.map((item) => renderLink(item, { flyout: true }))}
            </div>
          </div>
        ) : null}
      </div>
    )
  }

  const sidebar = (
    <aside className={`sidebar${mobileOpen ? ' open' : ''}${rail ? ' rail' : ''}`} aria-label="Primary">
      <div className="sidebar-brand">
        {rail ? (
          <strong className="brand-mark" title="Softmanager">
            S
          </strong>
        ) : (
          <div className="brand-block">
            <div className="brand-row">
              <strong>Softmanager</strong>
              <span className="version-pill">v{PLATFORM_VERSION}</span>
            </div>
            <div className="brand-sub">admin</div>
          </div>
        )}
      </div>

      {!rail && (
        <div className="nav-filter-wrap">
          <IconSearch size={14} className="nav-filter-icon" />
          <input
            className="nav-filter"
            name="nav-filter"
            placeholder="Filter..."
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            aria-label="Filter navigation"
          />
        </div>
      )}

      <nav className="sidebar-nav">
        {top.length > 0 && <div className="nav-block">{top.map((item) => renderLink(item))}</div>}

        {groups.map((group) => {
          if (rail) return renderRailGroup(group)

          const open = isOpen(group)
          const GroupIcon = group.icon
          return (
            <div key={group.id} className="nav-block">
              <button
                type="button"
                className="nav-group-toggle"
                onClick={() => toggleGroup(group.id)}
                title={group.label}
                aria-expanded={open}
              >
                <IconChevronMini open={open} />
                {GroupIcon ? <GroupIcon size={15} className="nav-ico" /> : null}
                <span className="nav-label">{group.label}</span>
              </button>
              {open ? (
                <div className="nav-children">
                  {group.items.map((item) => renderLink(item, { child: true }))}
                </div>
              ) : null}
            </div>
          )
        })}

        {bottom.length > 0 && (
          <div className="nav-block nav-bottom-block">
            {bottom.map((item) => renderLink(item))}
          </div>
        )}

        {empty && !rail && <p className="nav-empty">No matches</p>}
      </nav>

      <div className="sidebar-foot">
        <button
          type="button"
          className="sidebar-fold"
          onClick={() => setRail((c) => !c)}
          title={rail ? 'Expand sidebar' : 'Collapse sidebar'}
          aria-label={rail ? 'Expand sidebar' : 'Collapse sidebar'}
        >
          {rail ? <IconExpand size={15} /> : <IconCollapse size={15} />}
        </button>
        <div className={`sidebar-user${rail ? ' rail-user' : ''}`} title={userLabel}>
          <span className="avatar">{initials}</span>
          {!rail && (
            <>
              <div className="user-meta">
                <div className="user-id" title={me?.admin_user_id}>
                  {userLabel}
                </div>
                <div className="user-role">{roleLabel}</div>
              </div>
              <button type="button" className="secondary user-signout" onClick={() => void logout()}>
                Sign out
              </button>
            </>
          )}
        </div>
      </div>
    </aside>
  )

  return (
    <div className={`app-shell${rail ? ' rail-mode' : ''}`}>
      {mobileOpen && <div className="sidebar-backdrop" onClick={() => setMobileOpen(false)} />}
      {sidebar}
      <div className="main">
        <header className="topbar">
          <div className="topbar-left">
            <button
              type="button"
              className="secondary mobile-toggle"
              onClick={() => setMobileOpen((v) => !v)}
            >
              Menu
            </button>
            <nav className="top-crumbs" aria-label="Breadcrumb">
              {crumbs.map((c, i) => (
                <span key={`${c}-${i}`}>
                  {i > 0 ? <span className="crumb-sep"> / </span> : null}
                  <span className={i === crumbs.length - 1 ? 'crumb-current' : 'crumb-parent'}>
                    {c}
                  </span>
                </span>
              ))}
            </nav>
          </div>
          <GlobalSearchButton onOpen={() => setCmdkOpen(true)} />
        </header>
        <div className="content">
          <Outlet />
        </div>
      </div>
      <CommandPalette open={cmdkOpen} onClose={() => setCmdkOpen(false)} />
    </div>
  )
}

function IconChevronMini({ open }: { open: boolean }) {
  return (
    <svg
      width="12"
      height="12"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      className="nav-chevron"
      style={{ transform: open ? 'rotate(90deg)' : 'rotate(0deg)' }}
      aria-hidden
    >
      <path d="m9 18 6-6-6-6" />
    </svg>
  )
}
