import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  CreateDialog,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Product, ProductPlatform } from '../types'

const OS_OPTIONS = ['windows', 'macos', 'linux', 'ios', 'android']
const ARCH_OPTIONS = ['x86_64', 'aarch64', 'armv7', 'x86']

export function PlatformsPage() {
  const { me } = useAuth()
  const [items, setItems] = useState<ProductPlatform[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [os, setOs] = useState('windows')
  const [architecture, setArchitecture] = useState('x86_64')
  const [installerType, setInstallerType] = useState('')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [plats, prods] = await Promise.all([
      apiJson<{ items: ProductPlatform[] }>('/api/v1/admin/platforms'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
    ])
    if (plats.ok) setItems(plats.data?.items ?? [])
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
    const res = await apiJson('/api/v1/admin/platforms', {
      method: 'POST',
      body: JSON.stringify({
        product_id: productId,
        os,
        architecture,
        installer_type: installerType.trim() || null,
      }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setInstallerType('')
    setOpen(false)
    setMessage('Platform created')
    await load()
  }

  const productCode = (id: string) =>
    products.find((p) => p.id === id)?.product_code ?? id.slice(0, 8)

  const columns: ColumnDef<ProductPlatform>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'product',
      header: 'product',
      primary: true,
      cell: (r) => productCode(r.product_id),
      value: (r) => productCode(r.product_id),
    },
    {
      id: 'os',
      header: 'os',
      cell: (r) => <Badge>{r.os}</Badge>,
      value: (r) => r.os,
    },
    {
      id: 'arch',
      header: 'arch',
      cell: (r) => r.architecture,
      value: (r) => r.architecture,
    },
    {
      id: 'installer',
      header: 'installer',
      cell: (r) => <Muted>{r.installer_type || '—'}</Muted>,
      value: (r) => r.installer_type ?? '',
    },
    {
      id: 'supported',
      header: 'supported',
      cell: (r) => <StatusCheck active={r.is_supported === 1} />,
      value: (r) => r.is_supported,
    },
  ]

  const filters: FilterDef<ProductPlatform>[] = [
    {
      id: 'os',
      label: 'OS',
      options: [...new Set(items.map((i) => i.os))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.os,
    },
    {
      id: 'arch',
      label: 'Arch',
      options: [...new Set(items.map((i) => i.architecture))].map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.architecture,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="platforms"
        crumbs={['Licensing', 'Platforms']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search platforms..."
        message={message}
        primaryAction={{
          label: 'New platform',
          onClick: () => setOpen(true),
          disabled: !me?.can_write_products,
        }}
      />
      <CreateDialog
        title="New product platform"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create platform"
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
          OS
          <select value={os} onChange={(e) => setOs(e.target.value)}>
            {OS_OPTIONS.map((o) => (
              <option key={o} value={o}>
                {o}
              </option>
            ))}
          </select>
        </label>
        <label>
          Architecture
          <select value={architecture} onChange={(e) => setArchitecture(e.target.value)}>
            {ARCH_OPTIONS.map((a) => (
              <option key={a} value={a}>
                {a}
              </option>
            ))}
          </select>
        </label>
        <label>
          Installer type
          <input
            value={installerType}
            onChange={(e) => setInstallerType(e.target.value)}
            placeholder="msi, dmg, deb…"
          />
        </label>
      </CreateDialog>
    </>
  )
}
