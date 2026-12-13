import { useCallback, useEffect, useMemo, useState } from 'react'
import { apiJson } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  fmtDate,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Activation, License } from '../types'

export function ActivationsPage() {
  const { me } = useAuth()
  const [activations, setActivations] = useState<Activation[]>([])
  const [licenses, setLicenses] = useState<License[]>([])
  const [message, setMessage] = useState('')

  const loadLicenses = useCallback(async () => {
    const res = await apiJson<{ items: License[] }>('/api/v1/admin/licenses')
    if (res.ok) setLicenses(res.data?.items ?? [])
  }, [])

  const loadActivations = useCallback(async () => {
    const res = await apiJson<{ items: Activation[] }>('/api/v1/admin/activations')
    if (res.ok) setActivations(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void loadLicenses()
    void loadActivations()
  }, [loadLicenses, loadActivations])

  async function deactivate(id: string) {
    setMessage('')
    const res = await apiJson(`/api/v1/admin/activations/${id}/deactivate`, {
      method: 'POST',
    })
    if (!res.ok) {
      setMessage(`Deactivate failed (${res.status})`)
      return
    }
    setMessage('Activation deactivated')
    await loadActivations()
  }

  const hint = useMemo(() => {
    const m = new Map<string, string>()
    for (const l of licenses) m.set(l.id, l.license_key_hint)
    return m
  }, [licenses])

  const columns: ColumnDef<Activation>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'device_id',
      header: 'device',
      primary: true,
      cell: (r) => r.device_id,
      value: (r) => r.device_id,
    },
    {
      id: 'device_name',
      header: 'name',
      cell: (r) => r.device_name || '—',
      value: (r) => r.device_name ?? '',
    },
    {
      id: 'os',
      header: 'os',
      cell: (r) => <Muted>{r.os || '—'}</Muted>,
      value: (r) => r.os ?? '',
    },
    {
      id: 'license',
      header: 'license',
      cell: (r) => hint.get(r.license_id) ?? r.license_id.slice(0, 8),
      value: (r) => hint.get(r.license_id) ?? r.license_id,
    },
    {
      id: 'status',
      header: 'status',
      cell: (r) => <Badge tone={statusTone(r.status)}>{r.status}</Badge>,
      value: (r) => r.status,
    },
    {
      id: 'active',
      header: 'active',
      cell: (r) => <StatusCheck active={r.status.toLowerCase() === 'active'} />,
      value: (r) => (r.status.toLowerCase() === 'active' ? 1 : 0),
    },
    {
      id: 'activated_at',
      header: 'activated at',
      cell: (r) => <Muted>{fmtDate(r.activated_at)}</Muted>,
      value: (r) => r.activated_at,
    },
    {
      id: 'last_validated_at',
      header: 'last validated',
      defaultHidden: true,
      cell: (r) => <Muted>{fmtDate(r.last_validated_at)}</Muted>,
      value: (r) => r.last_validated_at ?? '',
    },
  ]

  const filters: FilterDef<Activation>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(activations.map((i) => i.status))].map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.status,
    },
    {
      id: 'license',
      label: 'License',
      options: licenses.map((l) => ({ value: l.id, label: l.license_key_hint })),
      getValue: (r) => r.license_id,
    },
  ]

  return (
    <ResourceTable
      resourceKey="activations"
      crumbs={['Licensing', 'Activations']}
      rows={activations}
      rowKey={(r) => r.id}
      columns={columns}
      filters={filters}
      searchPlaceholder="Search activations..."
      message={message}
      hideImport
      rowActions={(r) =>
        r.status === 'active' ? (
          <div className="row-actions">
            <button
              type="button"
              onClick={() => void deactivate(r.id)}
              disabled={!me?.can_write_licenses}
            >
              Deactivate
            </button>
            <button
              type="button"
              disabled={!me?.can_write_licenses}
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/activations/${r.id}/transfer`, {
                  method: 'POST',
                  body: JSON.stringify({ reactivate: true }),
                })
                setMessage(
                  res.ok
                    ? 'Device transfer: superseded + reactivated fingerprint'
                    : `Transfer failed (${res.status})`,
                )
                await loadActivations()
              }}
            >
              Transfer
            </button>
          </div>
        ) : null
      }
    />
  )
}
