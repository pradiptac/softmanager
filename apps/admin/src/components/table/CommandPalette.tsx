import { useEffect, useMemo, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { IconSearch } from '../../icons'
import { NAV_BOTTOM, NAV_GROUPS, NAV_TOP } from '../../nav'

type JumpItem = { to: string; label: string; group: string; kind: string }

function allJumps(): JumpItem[] {
  const items: JumpItem[] = [
    ...NAV_TOP.map((i) => ({ to: i.to, label: i.label, group: 'Overview', kind: 'Page' })),
  ]
  for (const g of NAV_GROUPS) {
    for (const i of g.items) {
      items.push({ to: i.to, label: i.label, group: g.label, kind: 'Table' })
    }
  }
  for (const i of NAV_BOTTOM) {
    items.push({ to: i.to, label: i.label, group: 'Operations', kind: 'Page' })
  }
  return items
}

export function CommandPalette({ open, onClose }: { open: boolean; onClose: () => void }) {
  const navigate = useNavigate()
  const [q, setQ] = useState('')
  const [cursor, setCursor] = useState(0)
  const jumps = useMemo(() => allJumps(), [])
  const filtered = useMemo(() => {
    const f = q.trim().toLowerCase()
    if (!f) return jumps
    return jumps.filter(
      (j) =>
        j.label.toLowerCase().includes(f) ||
        j.group.toLowerCase().includes(f) ||
        j.to.toLowerCase().includes(f),
    )
  }, [jumps, q])

  useEffect(() => {
    if (open) {
      setQ('')
      setCursor(0)
    }
  }, [open])

  useEffect(() => {
    setCursor(0)
  }, [q])

  if (!open) return null

  function go(item: JumpItem, newTab?: boolean) {
    onClose()
    if (newTab) window.open(item.to, '_blank')
    else navigate(item.to)
  }

  return (
    <div className="cmdk-backdrop" onClick={onClose}>
      <div
        className="cmdk-panel"
        role="dialog"
        aria-label="Search or jump to"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="cmdk-input-wrap">
          <IconSearch size={15} />
          <input
            autoFocus
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Search or jump to…"
            onKeyDown={(e) => {
              if (e.key === 'Escape') onClose()
              if (e.key === 'ArrowDown') {
                e.preventDefault()
                setCursor((c) => Math.min(filtered.length - 1, c + 1))
              }
              if (e.key === 'ArrowUp') {
                e.preventDefault()
                setCursor((c) => Math.max(0, c - 1))
              }
              if (e.key === 'Enter' && filtered[cursor]) {
                e.preventDefault()
                go(filtered[cursor]!, e.metaKey || e.ctrlKey)
              }
            }}
          />
          <span className="kbd">Esc</span>
        </div>
        <div className="cmdk-section-label">Jump to</div>
        <ul className="cmdk-list">
          {filtered.map((item, i) => (
            <li key={item.to}>
              <button
                type="button"
                className={`cmdk-item${i === cursor ? ' active' : ''}`}
                onMouseEnter={() => setCursor(i)}
                onClick={() => go(item)}
              >
                <span className="cmdk-item-main">
                  <strong>{item.label}</strong>
                  <span className="muted">{item.group}</span>
                </span>
                <span className="cmdk-tag">{item.kind}</span>
              </button>
            </li>
          ))}
          {!filtered.length && <li className="cmdk-empty">No matches</li>}
        </ul>
        <footer className="cmdk-foot">
          <span>↑↓ navigate</span>
          <span>↵ open</span>
          <span>⌘↵ new tab</span>
        </footer>
      </div>
    </div>
  )
}

export function GlobalSearchButton({ onOpen }: { onOpen: () => void }) {
  return (
    <button type="button" className="global-search" onClick={onOpen} aria-label="Search">
      <IconSearch size={14} />
      <span>Search...</span>
      <kbd className="kbd">⌘K</kbd>
    </button>
  )
}
