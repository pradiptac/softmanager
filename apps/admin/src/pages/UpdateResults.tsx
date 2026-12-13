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

type UpdateResultRow = {
  id: string
  license_id: string
  activation_id?: string | null
  event_result?: string | null
  created_at: string
}

export function UpdateResultsPage() {
  const [items, setItems] = useState<UpdateResultRow[]>([])
  const [activationId, setActivationId] = useState('')
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const q = activationId.trim() ? `?activation_id=${encodeURIComponent(activationId.trim())}` : ''
    const res = await apiJson<{ items: UpdateResultRow[] }>(`/api/v1/admin/update-results${q}`)
    if (res.ok) {
      setItems(res.data?.items ?? [])
      setMessage('')
    } else {
      setMessage(`Load failed (${res.status})`)
    }
  }, [activationId])

  useEffect(() => {
    void load()
  }, [load])

  const columns: ColumnDef<UpdateResultRow>[] = [
    {
      id: 'created_at',
      header: 'time',
      cell: (r) => <Muted>{fmtDate(r.created_at)}</Muted>,
      value: (r) => r.created_at,
    },
    {
      id: 'activation',
      header: 'activation',
      primary: true,
      cell: (r) => <Linkish>{(r.activation_id ?? '').slice(0, 8) || '—'}</Linkish>,
      value: (r) => r.activation_id ?? '',
    },
    {
      id: 'license',
      header: 'license',
      cell: (r) => r.license_id.slice(0, 8),
      value: (r) => r.license_id,
    },
    {
      id: 'result',
      header: 'result',
      cell: (r) => r.event_result ?? '—',
      value: (r) => r.event_result ?? '',
    },
  ]

  const filters: FilterDef<UpdateResultRow>[] = [
    {
      id: 'activation',
      label: 'Activation',
      options: [...new Set(items.map((i) => i.activation_id).filter(Boolean) as string[])].map(
        (s) => ({ value: s, label: s.slice(0, 8) }),
      ),
      getValue: (r) => r.activation_id ?? '',
    },
  ]

  return (
    <>
      <div className="row-actions" style={{ marginBottom: '0.75rem' }}>
        <input
          placeholder="filter by activation id"
          value={activationId}
          onChange={(e) => setActivationId(e.target.value)}
        />
        <button type="button" onClick={() => void load()}>
          Reload
        </button>
      </div>
      <ResourceTable
        resourceKey="update-results"
        crumbs={['Releases', 'Update results']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search update results..."
        message={message}
        hideImport
      />
    </>
  )
}
