import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { apiJson } from '../api'
import type { AnalyticsSummary, Health } from '../types'
import { API_BASE } from '../types'

export function DashboardPage() {
  const [health, setHealth] = useState<Health | null>(null)
  const [analytics, setAnalytics] = useState<AnalyticsSummary | null>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    void (async () => {
      const [h, a] = await Promise.all([
        apiJson<Health>('/health'),
        apiJson<AnalyticsSummary>('/api/v1/admin/analytics/summary'),
      ])
      setHealth(h.ok ? h.data : null)
      if (a.ok) setAnalytics(a.data)
      else setError(`Analytics unavailable (${a.status})`)
    })()
  }, [])

  const licensesTotal =
    analytics?.licenses_by_status.reduce((n, row) => n + row.count, 0) ?? 0

  return (
    <div>
      <p className="muted" style={{ marginTop: 0 }}>
        API {API_BASE}
        {health?.version ? ` · v${health.version}` : ''}
        {health?.phase ? ` · phase ${health.phase}` : ''}
        {' · '}
        <Link to="/help/changelog">changelog</Link>
        {' · '}
        <Link to="/help">help</Link>
      </p>
      <div className="stat-grid">
        <div className="card stat">
          <div className="label">Products</div>
          <div className="value">{analytics?.products ?? '—'}</div>
          <div className="hint">
            <Link to="/products">Manage</Link>
          </div>
        </div>
        <div className="card stat">
          <div className="label">Customers</div>
          <div className="value">{analytics?.customers ?? '—'}</div>
          <div className="hint">
            <Link to="/customers">Manage</Link>
          </div>
        </div>
        <div className="card stat">
          <div className="label">Licenses</div>
          <div className="value">{licensesTotal || '—'}</div>
          <div className="hint">
            <Link to="/licenses">By status below</Link>
          </div>
        </div>
        <div className="card stat">
          <div className="label">Active devices</div>
          <div className="value">{analytics?.activations_active ?? '—'}</div>
          <div className="hint">
            <Link to="/activations">Activations</Link>
          </div>
        </div>
        <div className="card stat">
          <div className="label">Validations 24h</div>
          <div className="value">{analytics?.validations_ok_24h ?? '—'}</div>
          <div className="hint" style={{ color: 'var(--critical)' }}>
            fails {analytics?.validation_failures_24h ?? '—'}
          </div>
        </div>
        <div className="card stat">
          <div className="label">Downloads 24h</div>
          <div className="value">{analytics?.download_authorizations_24h ?? '—'}</div>
          <div className="hint">updates {analytics?.update_results_24h ?? '—'}</div>
        </div>
        <div className="card stat">
          <div className="label">Artifact uploads</div>
          <div className="value">{analytics?.artifact_uploads ?? '—'}</div>
          <div className="hint">
            <Link to="/uploads">Uploads</Link>
          </div>
        </div>
        <div className="card stat">
          <div className="label">API health</div>
          <div className="value" style={{ fontSize: '1.1rem' }}>
            {health?.status ?? '—'}
          </div>
          <div className="hint">{health?.service ?? 'softmanager-api'}</div>
        </div>
      </div>

      <div className="grid-2">
        <section className="panel">
          <h2>Licenses by status</h2>
          <ul className="list">
            {(analytics?.licenses_by_status ?? []).map((row) => (
              <li key={row.label}>
                <span>{row.label}</span>
                <strong>{row.count}</strong>
              </li>
            ))}
            {!analytics?.licenses_by_status?.length ? <li className="muted">No data</li> : null}
          </ul>
        </section>
        <section className="panel">
          <h2>Releases by channel</h2>
          <ul className="list">
            {(analytics?.releases_by_channel ?? []).map((row) => (
              <li key={row.label}>
                <span>{row.label}</span>
                <strong>{row.count}</strong>
              </li>
            ))}
            {!analytics?.releases_by_channel?.length ? <li className="muted">No data</li> : null}
          </ul>
        </section>
      </div>

      {analytics?.notes?.length ? (
        <section className="panel">
          <h2>Notes</h2>
          <ul className="list">
            {analytics.notes.map((n) => (
              <li key={n} className="muted">
                {n}
              </li>
            ))}
          </ul>
        </section>
      ) : null}
      {error ? <p className="warn">{error}</p> : null}
    </div>
  )
}
