import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import {
  fmtDate,
  Linkish,
  Muted,
  ResourceTable,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { AuditItem } from '../types'

export function AuditPage() {
  const [items, setItems] = useState<AuditItem[]>([])
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const res = await apiJson<{ items: AuditItem[] }>('/api/v1/admin/audit?limit=200')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function exportAudit() {
    const res = await apiJson('/api/v1/admin/audit/export')
    setMessage(res.ok ? 'Audit export ready (payloads redacted)' : `Export failed (${res.status})`)
  }

  const columns: ColumnDef<AuditItem>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'created_at',
      header: 'created at',
      cell: (r) => <Muted>{fmtDate(r.created_at)}</Muted>,
      value: (r) => r.created_at,
    },
    {
      id: 'action',
      header: 'action',
      primary: true,
      cell: (r) => r.action,
      value: (r) => r.action,
    },
    {
      id: 'entity_type',
      header: 'entity',
      cell: (r) => r.entity_type,
      value: (r) => r.entity_type,
    },
    {
      id: 'entity_id',
      header: 'entity id',
      cell: (r) => <Muted>{r.entity_id ? r.entity_id.slice(0, 12) : '—'}</Muted>,
      value: (r) => r.entity_id ?? '',
    },
    {
      id: 'request_id',
      header: 'request id',
      defaultHidden: true,
      cell: (r) => <Muted>{r.request_id ? r.request_id.slice(0, 12) : '—'}</Muted>,
      value: (r) => r.request_id ?? '',
    },
  ]

  const filters: FilterDef<AuditItem>[] = [
    {
      id: 'action',
      label: 'Action',
      options: [...new Set(items.map((i) => i.action))].slice(0, 40).map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.action,
    },
    {
      id: 'entity_type',
      label: 'Entity',
      options: [...new Set(items.map((i) => i.entity_type))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.entity_type,
    },
  ]

  return (
    <ResourceTable
      resourceKey="audit"
      crumbs={['Audit log']}
      rows={items}
      rowKey={(r) => r.id}
      columns={columns}
      filters={filters}
      searchPlaceholder="Search audit log..."
      message={message}
      hideImport
      emptyTitle="No audit events yet"
      primaryAction={{
        label: 'Export redacted',
        onClick: () => void exportAudit(),
        plus: false,
      }}
      rowActions={() => (
        <div className="row-actions">
          <button type="button" onClick={() => void load()}>
            Refresh
          </button>
        </div>
      )}
    />
  )
}
