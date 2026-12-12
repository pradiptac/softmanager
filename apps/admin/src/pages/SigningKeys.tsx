import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { SigningKey } from '../types'

export function SigningKeysPage() {
  const { me } = useAuth()
  const [keys, setKeys] = useState<SigningKey[]>([])
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const res = await apiJson<{ items: SigningKey[] }>('/api/v1/admin/signing-keys')
    if (res.ok) setKeys(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function publish() {
    const res = await apiJson('/api/v1/admin/signing-keys/publish', { method: 'POST' })
    setMessage(
      res.ok ? 'Published active lease signing public key' : `Publish failed (${res.status})`,
    )
    await load()
  }

  const columns: ColumnDef<SigningKey>[] = [
    {
      id: 'key_id',
      header: 'key id',
      primary: true,
      cell: (r) => <Linkish>{r.key_id}</Linkish>,
      value: (r) => r.key_id,
    },
    {
      id: 'algorithm',
      header: 'algorithm',
      cell: (r) => <Badge>{r.algorithm}</Badge>,
      value: (r) => r.algorithm,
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
      id: 'public_key',
      header: 'public key',
      cell: (r) => <Muted>{`${r.public_key.slice(0, 24)}…`}</Muted>,
      value: (r) => r.public_key,
    },
  ]

  const filters: FilterDef<SigningKey>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(keys.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
  ]

  return (
    <ResourceTable
      resourceKey="signing-keys"
      crumbs={['Releases', 'Signing keys']}
      rows={keys}
      rowKey={(r) => r.key_id}
      columns={columns}
      filters={filters}
      searchPlaceholder="Search signing keys..."
      message={message}
      hideImport
      emptyTitle="No keys published"
      primaryAction={{
        label: 'Publish active key',
        onClick: () => void publish(),
        disabled: !me?.can_write_licenses,
        plus: false,
      }}
    />
  )
}
