import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  CreateDialog,
  Linkish,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Product, ReleaseChannel } from '../types'

export function ChannelsPage() {
  const { me } = useAuth()
  const [items, setItems] = useState<ReleaseChannel[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [channelCode, setChannelCode] = useState('stable')
  const [name, setName] = useState('Stable')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [chs, prods] = await Promise.all([
      apiJson<{ items: ReleaseChannel[] }>('/api/v1/admin/channels'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
    ])
    if (chs.ok) setItems(chs.data?.items ?? [])
    if (prods.ok) {
      const list = prods.data?.items ?? []
      setProducts(list)
      setProductId((cur) => cur || list[0]?.id || '')
    }
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    setMessage('')
    const res = await apiJson('/api/v1/admin/channels', {
      method: 'POST',
      body: JSON.stringify({
        product_id: productId,
        channel_code: channelCode,
        name,
      }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setOpen(false)
    setMessage('Channel created')
    await load()
  }

  const productCode = (id: string) =>
    products.find((p) => p.id === id)?.product_code ?? id.slice(0, 8)

  const columns: ColumnDef<ReleaseChannel>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'code',
      header: 'code',
      primary: true,
      cell: (r) => r.channel_code,
      value: (r) => r.channel_code,
    },
    {
      id: 'name',
      header: 'name',
      primary: true,
      cell: (r) => r.name,
      value: (r) => r.name,
    },
    {
      id: 'product',
      header: 'product',
      cell: (r) => productCode(r.product_id),
      value: (r) => productCode(r.product_id),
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
  ]

  const filters: FilterDef<ReleaseChannel>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(items.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="channels"
        crumbs={['Releases', 'Channels']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search channels..."
        message={message}
        primaryAction={{
          label: 'New channel',
          onClick: () => setOpen(true),
          disabled: !me?.can_write_releases,
        }}
        rowActions={(r) => (
          <div className="row-actions">
            <button
              type="button"
              disabled={!me?.can_write_releases}
              onClick={async () => {
                const next = r.status === 'active' ? 'inactive' : 'active'
                const res = await apiJson(`/api/v1/admin/channels/${r.id}/status`, {
                  method: 'POST',
                  body: JSON.stringify({ status: next }),
                })
                setMessage(
                  res.ok
                    ? next === 'inactive'
                      ? 'Channel frozen (inactive)'
                      : 'Channel active'
                    : errMessage(res.data, res.status),
                )
                await load()
              }}
            >
              {r.status === 'active' ? 'Freeze' : 'Unfreeze'}
            </button>
          </div>
        )}
      />
      <CreateDialog
        title="New release channel"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create channel"
      >
        <label>
          Product
          <select value={productId} onChange={(e) => setProductId(e.target.value)} required>
            {products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.product_code} — {p.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Channel code
          <input
            value={channelCode}
            onChange={(e) => setChannelCode(e.target.value)}
            required
            placeholder="stable, beta, nightly"
          />
        </label>
        <label>
          Name
          <input value={name} onChange={(e) => setName(e.target.value)} required />
        </label>
      </CreateDialog>
    </>
  )
}
