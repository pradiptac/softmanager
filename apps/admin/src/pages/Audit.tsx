import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import type { AuditItem } from '../types'

export function AuditPage() {
  const [items, setItems] = useState<AuditItem[]>([])
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const res = await apiJson<{ items: AuditItem[] }>('/api/v1/admin/audit?limit=50')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function exportAudit() {
    const res = await apiJson('/api/v1/admin/audit/export')
    setMessage(
      res.ok ? 'Audit export ready (payloads redacted)' : `Export failed (${res.status})`,
    )
  }

  return (
    <div>
      <section className="panel">
        <h2>Audit trail</h2>
        <div className="actions" style={{ marginBottom: '0.75rem' }}>
          <button type="button" onClick={() => void load()}>
            Refresh
          </button>
          <button type="button" onClick={() => void exportAudit()}>
            Export audit (redacted)
          </button>
        </div>
        {message ? <p className="ok">{message}</p> : null}
        <ul className="list">
          {items.map((a) => (
            <li key={a.id}>
              <span>
                {a.created_at} · {a.action} · {a.entity_type}
                {a.entity_id ? ` · ${a.entity_id}` : ''}
              </span>
              {a.request_id ? <span className="muted">{a.request_id}</span> : null}
            </li>
          ))}
          {!items.length ? <li className="muted">No audit events yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
