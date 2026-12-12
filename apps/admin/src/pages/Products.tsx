import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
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
import type { Product } from '../types'

export function ProductsPage() {
  const [items, setItems] = useState<Product[]>([])
  const [code, setCode] = useState('')
  const [name, setName] = useState('')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const res = await apiJson<{ items: Product[] }>('/api/v1/admin/products')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    setMessage('')
    const res = await apiJson('/api/v1/admin/products', {
      method: 'POST',
      body: JSON.stringify({ product_code: code, name }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setCode('')
    setName('')
    setOpen(false)
    setMessage('Product created')
    await load()
  }

  const columns: ColumnDef<Product>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'product_code',
      header: 'code',
      primary: true,
      cell: (r) => r.product_code,
      value: (r) => r.product_code,
    },
    {
      id: 'name',
      header: 'name',
      primary: true,
      cell: (r) => r.name,
      value: (r) => r.name,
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

  const filters: FilterDef<Product>[] = [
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
        resourceKey="products"
        crumbs={['Licensing', 'Products']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search products..."
        message={message}
        primaryAction={{ label: 'New product', onClick: () => setOpen(true) }}
      />
      <CreateDialog
        title="New product"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create product"
      >
        <label>
          Product code
          <input value={code} onChange={(e) => setCode(e.target.value)} required />
        </label>
        <label>
          Name
          <input value={name} onChange={(e) => setName(e.target.value)} required />
        </label>
      </CreateDialog>
    </>
  )
}
