import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import {
  Badge,
  fmtDate,
  Linkish,
  Muted,
  ResourceTable,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { DiagnosticEntry, DiagnosticsResponse } from '../types'
import { SystemShell } from './systemShared'

function severityTone(sev: string) {
  const s = sev.toLowerCase()
  if (s === 'error' || s === 'critical') return statusTone('failed')
  if (s === 'warn' || s === 'warning') return statusTone('warn')
  if (s === 'good' || s === 'ok') return statusTone('ok')
  return statusTone('info')
}

export function SystemDiagnosticsPage() {
  const [items, setItems] = useState<DiagnosticEntry[]>([])
  const [notes, setNotes] = useState<string[]>([])
  const [windowHours, setWindowHours] = useState(72)
  const [hours, setHours] = useState(72)
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(true)
  const [generatedAt, setGeneratedAt] = useState<number | null>(null)

  const load = useCallback(async () => {
    setLoading(true)
    setError('')
    const res = await apiJson<DiagnosticsResponse>(
      `/api/v1/admin/system/diagnostics?hours=${hours}&limit=300`,
    )
    if (res.ok && res.data) {
      setItems(res.data.items)
      setNotes(res.data.notes)
      setWindowHours(res.data.window_hours)
      setGeneratedAt(res.data.generated_at_ms)
    } else {
      setItems([])
      setError(`Diagnostics unavailable (${res.status})`)
    }
    setLoading(false)
  }, [hours])

  useEffect(() => {
    void load()
  }, [load])

  const columns: ColumnDef<DiagnosticEntry>[] = [
    {
      id: 'created_at',
      header: 'time',
      cell: (r) => <Muted>{fmtDate(r.created_at)}</Muted>,
      value: (r) => r.created_at,
    },
    {
      id: 'severity',
      header: 'severity',
      cell: (r) => <Badge tone={severityTone(r.severity)}>{r.severity}</Badge>,
      value: (r) => r.severity,
    },
    {
      id: 'source',
      header: 'source',
      cell: (r) => <Muted>{r.source}</Muted>,
      value: (r) => r.source,
    },
    {
      id: 'category',
      header: 'category',
      cell: (r) => r.category,
      value: (r) => r.category,
    },
    {
      id: 'summary',
      header: 'summary',
      primary: true,
      cell: (r) => r.summary,
      value: (r) => r.summary,
    },
    {
      id: 'detail',
      header: 'detail',
      cell: (r) => <Muted>{r.detail}</Muted>,
      value: (r) => r.detail,
    },
    {
      id: 'entity_id',
      header: 'entity',
      defaultHidden: true,
      cell: (r) =>
        r.entity_id ? <Linkish>{r.entity_id.slice(0, 12)}</Linkish> : <Muted>—</Muted>,
      value: (r) => r.entity_id ?? '',
    },
    {
      id: 'request_id',
      header: 'request id',
      defaultHidden: true,
      cell: (r) =>
        r.request_id ? <Muted>{r.request_id.slice(0, 12)}</Muted> : <Muted>—</Muted>,
      value: (r) => r.request_id ?? '',
    },
  ]

  const filters: FilterDef<DiagnosticEntry>[] = [
    {
      id: 'severity',
      label: 'Severity',
      options: [...new Set(items.map((i) => i.severity))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.severity,
    },
    {
      id: 'source',
      label: 'Source',
      options: [...new Set(items.map((i) => i.source))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.source,
    },
    {
      id: 'category',
      label: 'Category',
      options: [...new Set(items.map((i) => i.category))].slice(0, 40).map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.category,
    },
  ]

  return (
    <SystemShell
      title="Diagnostic Log"
      subtitle="Merged license events, activation attempts, upload failures, and audit — for bug hunting."
      loading={loading}
      error={error}
      onRefresh={() => void load()}
    >
      <div className="system-diag-controls">
        <label>
          Window
          <select value={hours} onChange={(e) => setHours(Number(e.target.value))}>
            <option value={24}>Last 24 hours</option>
            <option value={72}>Last 72 hours</option>
            <option value={168}>Last 7 days</option>
          </select>
        </label>
        <p className="muted">
          Showing {windowHours}h window
          {generatedAt ? ` · generated ${new Date(generatedAt).toLocaleString()}` : ''}
          {` · ${items.length} events`}
        </p>
      </div>

      <ResourceTable
        resourceKey="system-diagnostics"
        crumbs={['System', 'Diagnostic Log']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search diagnostic log..."
        loading={loading}
        hideImport
        emptyTitle="No diagnostic events in this window"
      />

      {notes.length ? (
        <section className="panel">
          <h2>Notes</h2>
          <ul className="list">
            {notes.map((n) => (
              <li key={n} className="muted">
                {n}
              </li>
            ))}
          </ul>
        </section>
      ) : null}
    </SystemShell>
  )
}
