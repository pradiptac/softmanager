import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson } from '../api'
import {
  Badge,
  CreateDialog,
  fmtDate,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Product, ReleaseItem } from '../types'

export function ReleasesPage() {
  const [releases, setReleases] = useState<ReleaseItem[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [version, setVersion] = useState('1.0.0')
  const [uploadId, setUploadId] = useState('')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [r, p] = await Promise.all([
      apiJson<{ items: ReleaseItem[] }>('/api/v1/admin/releases'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
    ])
    if (r.ok) setReleases(r.data?.items ?? [])
    if (p.ok) setProducts(p.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    if (!productId) return
    const res = await apiJson('/api/v1/admin/releases', {
      method: 'POST',
      body: JSON.stringify({
        product_id: productId,
        channel_code: 'stable',
        version,
        platform: 'windows',
        architecture: 'x86_64',
        rollout_percentage: 100,
      }),
    })
    setMessage(res.ok ? 'Release draft created' : `Create release failed (${res.status})`)
    if (res.ok) setOpen(false)
    await load()
  }

  const columns: ColumnDef<ReleaseItem>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'version',
      header: 'version',
      primary: true,
      cell: (r) => r.version,
      value: (r) => r.version,
    },
    {
      id: 'platform',
      header: 'platform',
      cell: (r) => `${r.platform}/${r.architecture}`,
      value: (r) => `${r.platform}/${r.architecture}`,
    },
    {
      id: 'status',
      header: 'status',
      cell: (r) => <Badge tone={statusTone(r.status)}>{r.status}</Badge>,
      value: (r) => r.status,
    },
    {
      id: 'validated',
      header: 'validated',
      cell: (r) => <StatusCheck active={!!r.validated_at} />,
      value: (r) => (r.validated_at ? 1 : 0),
    },
    {
      id: 'validated_at',
      header: 'validated at',
      defaultHidden: true,
      cell: (r) => <Muted>{fmtDate(r.validated_at)}</Muted>,
      value: (r) => r.validated_at ?? '',
    },
  ]

  const filters: FilterDef<ReleaseItem>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(releases.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
    {
      id: 'platform',
      label: 'Platform',
      options: [...new Set(releases.map((i) => i.platform))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.platform,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="releases"
        crumbs={['Releases', 'Releases']}
        rows={releases}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search releases..."
        message={message}
        hideImport
        primaryAction={{ label: 'New release', onClick: () => setOpen(true) }}
        rowActions={(r) => (
          <div className="row-actions">
            <input
              placeholder="upload id"
              value={uploadId}
              onChange={(e) => setUploadId(e.target.value)}
              style={{ width: '7rem', height: '1.6rem', fontSize: '0.72rem' }}
            />
            <button
              type="button"
              onClick={async () => {
                await apiJson(`/api/v1/admin/releases/${r.id}/files`, {
                  method: 'POST',
                  body: JSON.stringify({ upload_id: uploadId }),
                })
                await load()
              }}
            >
              Attach
            </button>
            <button
              type="button"
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/releases/${r.id}/validate`, {
                  method: 'POST',
                })
                setMessage(
                  res.ok ? 'Release validated (manifest signed)' : `Validate failed (${res.status})`,
                )
                await load()
              }}
            >
              Validate
            </button>
            <button
              type="button"
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/releases/${r.id}/publish`, {
                  method: 'POST',
                })
                setMessage(res.ok ? 'Release published' : `Publish failed (${res.status})`)
                await load()
              }}
            >
              Publish
            </button>
            <button
              type="button"
              onClick={async () => {
                await apiJson(`/api/v1/admin/releases/${r.id}/disable`, { method: 'POST' })
                await load()
              }}
            >
              Disable
            </button>
          </div>
        )}
      />
      <CreateDialog
        title="Create draft release"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create draft"
      >
        <label>
          Product
          <select value={productId} onChange={(e) => setProductId(e.target.value)} required>
            <option value="">Product…</option>
            {products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.product_code}
              </option>
            ))}
          </select>
        </label>
        <label>
          Version
          <input value={version} onChange={(e) => setVersion(e.target.value)} required />
        </label>
      </CreateDialog>
    </>
  )
}
