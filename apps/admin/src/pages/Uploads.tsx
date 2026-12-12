import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  CreateDialog,
  Linkish,
  Muted,
  ResourceTable,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import { API_BASE, type Product, type UploadItem } from '../types'

export function UploadsPage() {
  const { me } = useAuth()
  const [uploads, setUploads] = useState<UploadItem[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [file, setFile] = useState<File | null>(null)
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [u, p] = await Promise.all([
      apiJson<{ items: UploadItem[] }>('/api/v1/admin/uploads'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
    ])
    if (u.ok) setUploads(u.data?.items ?? [])
    if (p.ok) setProducts(p.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onUpload(_e: FormEvent) {
    if (!file || !productId) return
    setMessage('')
    const auth = await apiJson<{
      mode?: string
      upload_url?: string
      worker_upload_path?: string
      upload_token?: string
      upload_id?: string
    }>('/api/v1/admin/uploads/authorize', {
      method: 'POST',
      body: JSON.stringify({
        product_id: productId,
        file_name: file.name,
        content_type: file.type || 'application/octet-stream',
        expected_size: file.size,
      }),
    })
    if (!auth.ok || !auth.data) {
      setMessage(`Authorize upload failed (${auth.status})`)
      return
    }
    const session = auth.data
    if (session.mode === 'presigned' && session.upload_url) {
      const put = await fetch(session.upload_url, {
        method: 'PUT',
        headers: { 'content-type': file.type || 'application/octet-stream' },
        body: file,
      })
      if (!put.ok) {
        setMessage(`Direct R2 PUT failed (${put.status})`)
        return
      }
    } else if (session.worker_upload_path && session.upload_token) {
      const put = await fetch(`${API_BASE}${session.worker_upload_path}`, {
        method: 'PUT',
        headers: { Authorization: `Bearer ${session.upload_token}` },
        body: file,
      })
      if (!put.ok) {
        setMessage(`Worker upload failed (${put.status})`)
        return
      }
    } else {
      setMessage('Authorize response missing upload mode')
      return
    }
    const done = await apiJson<{ object_key?: string; sha256?: string }>(
      `/api/v1/admin/uploads/${session.upload_id}/complete`,
      { method: 'POST' },
    )
    if (!done.ok) {
      setMessage(`Complete failed (${done.status})`)
      return
    }
    setMessage(`Verified upload ${done.data?.object_key} (${done.data?.sha256?.slice(0, 12)}…)`)
    setFile(null)
    setOpen(false)
    await load()
  }

  const columns: ColumnDef<UploadItem>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'file_name',
      header: 'file',
      primary: true,
      cell: (r) => r.file_name,
      value: (r) => r.file_name,
    },
    {
      id: 'status',
      header: 'status',
      cell: (r) => <Badge tone={statusTone(r.status)}>{r.status}</Badge>,
      value: (r) => r.status,
    },
    {
      id: 'object_key',
      header: 'object key',
      cell: (r) => <Muted>{r.object_key}</Muted>,
      value: (r) => r.object_key,
    },
    {
      id: 'sha256',
      header: 'sha256',
      cell: (r) => <Muted>{r.actual_sha256 ? `${r.actual_sha256.slice(0, 16)}…` : '—'}</Muted>,
      value: (r) => r.actual_sha256 ?? '',
    },
  ]

  const filters: FilterDef<UploadItem>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(uploads.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="uploads"
        crumbs={['Releases', 'Uploads']}
        rows={uploads}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search uploads..."
        message={message}
        hideImport
        primaryAction={{
          label: 'New upload',
          onClick: () => setOpen(true),
          disabled: !me?.can_write_licenses,
        }}
      />
      <CreateDialog
        title="Upload artifact"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onUpload}
        submitLabel="Upload & verify"
      >
        <p className="muted">Server-generated R2 keys; verify checksum before release attach.</p>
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
          File
          <input type="file" onChange={(e) => setFile(e.target.files?.[0] ?? null)} required />
        </label>
      </CreateDialog>
    </>
  )
}
