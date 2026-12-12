import { useCallback, useEffect, useState, type ReactNode } from 'react'
import { apiJson } from '../api'
import { Badge, statusTone } from '../components/table'
import type { SystemStatus, SystemSuggestion } from '../types'

export function useSystemStatus() {
  const [data, setData] = useState<SystemStatus | null>(null)
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(true)
  const [latencyMs, setLatencyMs] = useState<number | null>(null)

  const load = useCallback(async () => {
    setLoading(true)
    setError('')
    const started = performance.now()
    const res = await apiJson<SystemStatus>('/api/v1/admin/system/status')
    setLatencyMs(Math.round(performance.now() - started))
    if (res.ok && res.data) setData(res.data)
    else {
      setData(null)
      setError(`System status unavailable (${res.status})`)
    }
    setLoading(false)
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  return { data, error, loading, latencyMs, reload: load }
}

export function fmtBytes(n: number): string {
  if (!n) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let v = n
  let i = 0
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024
    i += 1
  }
  return `${v < 10 && i > 0 ? v.toFixed(1) : Math.round(v)} ${units[i]}`
}

export function SuggestionList({ items }: { items: SystemSuggestion[] }) {
  return (
    <ul className="suggestion-list">
      {items.map((s) => (
        <li key={s.title} className={`suggestion sev-${s.severity}`}>
          <div className="suggestion-head">
            <Badge tone={statusTone(s.severity === 'good' ? 'active' : s.severity)}>{s.severity}</Badge>
            <strong>{s.title}</strong>
          </div>
          <p>{s.detail}</p>
        </li>
      ))}
    </ul>
  )
}

export function SystemShell({
  title,
  subtitle,
  loading,
  error,
  onRefresh,
  children,
}: {
  title: string
  subtitle: string
  loading: boolean
  error: string
  onRefresh: () => void
  children: ReactNode
}) {
  return (
    <div className="system-page">
      <div className="system-head">
        <div>
          <h2>{title}</h2>
          <p className="muted">{subtitle}</p>
        </div>
        <button type="button" className="btn-chrome" onClick={onRefresh} disabled={loading}>
          Refresh
        </button>
      </div>
      {loading && !children ? <p className="muted">Loading…</p> : null}
      {error ? <p className="warn">{error}</p> : null}
      {children}
    </div>
  )
}

export function MetricCard({
  label,
  value,
  hint,
}: {
  label: string
  value: ReactNode
  hint?: ReactNode
}) {
  return (
    <div className="card stat">
      <div className="label">{label}</div>
      <div className="value" style={{ fontSize: typeof value === 'string' && String(value).length > 8 ? '1.15rem' : undefined }}>
        {value}
      </div>
      {hint ? <div className="hint">{hint}</div> : null}
    </div>
  )
}

export function KvTable({ rows }: { rows: { key: string; value: ReactNode }[] }) {
  return (
    <table className="kv-table">
      <tbody>
        {rows.map((r) => (
          <tr key={r.key}>
            <th>{r.key}</th>
            <td>{r.value}</td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
