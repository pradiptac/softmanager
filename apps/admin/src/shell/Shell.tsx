import { useState } from 'react'
import { NavLink, Outlet, useLocation } from 'react-router-dom'
import { useAuth } from '../auth'
import { NAV_GROUPS, titleForPath } from '../nav'
import { PLATFORM_VERSION } from '../releaseInfo'

export function Shell() {
  const { me, logout } = useAuth()
  const location = useLocation()
  const [open, setOpen] = useState(false)

  return (
    <div className="app-shell">
      <aside className={`sidebar${open ? ' open' : ''}`}>
        <div className="sidebar-brand">
          <div>
            <strong>Softmanager</strong>
            <span className="version-pill">v{PLATFORM_VERSION}</span>
          </div>
          <span>admin</span>
        </div>
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="nav-group">
            <div className="nav-group-label">{group.label}</div>
            {group.items.map((item) => (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.to === '/'}
                className={({ isActive }) => `nav-link${isActive ? ' active' : ''}`}
                onClick={() => setOpen(false)}
              >
                {item.label}
              </NavLink>
            ))}
          </div>
        ))}
      </aside>
      <div className="main">
        <header className="topbar">
          <div>
            <button type="button" className="secondary mobile-toggle" onClick={() => setOpen((v) => !v)}>
              Menu
            </button>
            <h1>{titleForPath(location.pathname)}</h1>
          </div>
          <div className="meta">
            {me?.admin_user_id}
            {me?.can_write_licenses ? ' · write' : ' · read'}
            {' · '}
            <button type="button" className="secondary" onClick={() => void logout()}>
              Sign out
            </button>
          </div>
        </header>
        <div className="content">
          <Outlet />
        </div>
      </div>
    </div>
  )
}
