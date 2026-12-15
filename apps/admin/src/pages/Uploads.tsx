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
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import { API_BASE, type Product, type UploadItem } from '../types'
import { formatBytes, putFileWithProgress } from '../uploadProgress'

type Phase = 'idle' | 'authorizing' | 'uploading' | 'verifying'

export function UploadsPage() {
  const { me } = useAuth()
  const [uploads, setUploads] = useState<UploadItem[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [file, setFile] = useState<File | null>(null)
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const [open, setOpen] = useState(false)
  const [phase, setPhase] = useState<Phase>('idle')
  const [percent, setPercent] = useState(0)
  const [loaded, setLoaded] = useState(0)
  const [total, setTotal] = useState(0)
  const canWrite = !!(me?.can_write_releases || me?.can_write_products)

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

  function resetProgress() {
    setPhase('idle')
    setPercent(0)
    setLoaded(0)
    setTotal(0)
  }

  async function purgeIds(ids: string[], clear: () => void) {
    if (!ids.length) return
    if (!window.confirm(`Delete ${ids.length} upload session(s) and their R2 objects?`)) return
    setBusy(true)
    setMessage('')
    const res = await apiJson<{ deleted?: number; r2_delete_errors?: number }>(
      '/api/v1/admin/uploads/purge',
      { method: 'POST', body: JSON.stringify({ ids }) },
    )
    setBusy(false)
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    const deleted = res.data?.deleted ?? 0
    const r2err = res.data?.r2_delete_errors ?? 0
    setMessage(
      r2err
        ? `Removed ${deleted} row(s); ${r2err} R2 delete warning(s).`
        : `Removed ${deleted} orphaned/stale upload(s).`,
    )
    clear()
    await load()
  }

  async function purgeAllStale() {
    if (
      !window.confirm(
        'Delete all orphaned, failed, and expired uploads (DB rows + R2 objects)?',
      )
    ) {
      return
    }
    setBusy(true)
    setMessage('')
    const res = await apiJson<{ deleted?: number; r2_delete_errors?: number }>(
      '/api/v1/admin/uploads/purge',
      { method: 'POST', body: JSON.stringify({ all_stale: true }) },
    )
    setBusy(false)
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setMessage(`Removed ${res.data?.deleted ?? 0} stale upload(s).`)
    await load()
  }

  async function onUpload(_e: FormEvent) {
    if (!file || !productId) return
    setMessage('')
    setBusy(true)
    setPhase('authorizing')
    setPercent(0)
    setLoaded(0)
    setTotal(file.size)

    const auth = await apiJson<{
      mode?: string
      upload_url?: string
      worker_upload_path?: string
      upload_token?: string
      upload_id?: string
      max_bytes?: number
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
      setBusy(false)
      resetProgress()
      setMessage(`Authorize failed: ${errMessage(auth.data, auth.status)}`)
      return
    }

    const session = auth.data
    setPhase('uploading')
    setPercent(0)
    setLoaded(0)
    setTotal(file.size)

    try {
      if (session.mode === 'presigned' && session.upload_url) {
        const put = await putFileWithProgress(
          session.upload_url,
          file,
          { 'content-type': file.type || 'application/octet-stream' },
          (p) => {
            setLoaded(p.loaded)
            setTotal(p.total)
            setPercent(p.percent)
          },
        )
        if (!put.ok) {
          setBusy(false)
          resetProgress()
          setMessage(
            `Direct R2 PUT failed (${put.status}). Check R2 bucket CORS for this admin origin.`,
          )
          await load()
          return
        }
      } else if (session.worker_upload_path && session.upload_token) {
        if (file.size > 100 * 1024 * 1024) {
          setBusy(false)
          resetProgress()
          setMessage(
            'File exceeds Worker 100 MiB limit. Configure R2 S3 API credentials for presigned uploads.',
          )
          await load()
          return
        }
        const put = await putFileWithProgress(
          `${API_BASE}${session.worker_upload_path}`,
          file,
          { Authorization: `Bearer ${session.upload_token}` },
          (p) => {
            setLoaded(p.loaded)
            setTotal(p.total)
            setPercent(p.percent)
          },
        )
        if (!put.ok) {
          setBusy(false)
          resetProgress()
          setMessage(
            `Worker upload failed (${put.status}). Large files need R2 presign credentials.`,
          )
          await load()
          return
        }
      } else {
        setBusy(false)
        resetProgress()
        setMessage('Authorize response missing upload mode')
        return
      }
    } catch (err) {
      setBusy(false)
      resetProgress()
      setMessage(err instanceof Error ? err.message : 'Upload failed')
      await load()
      return
    }

    setPhase('verifying')
    setPercent(100)
    const done = await apiJson<{ object_key?: string; sha256?: string }>(
      `/api/v1/admin/uploads/${session.upload_id}/complete`,
      { method: 'POST' },
    )
    setBusy(false)
    resetProgress()
    if (!done.ok) {
      setMessage(`Complete failed: ${errMessage(done.data, done.status)}`)
      await load()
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

  const staleCount = uploads.filter((u) =>
    ['orphaned', 'failed', 'expired'].includes(u.status),
  ).length

  const phaseLabel =
    phase === 'authorizing'
      ? 'Authorizing…'
      : phase === 'uploading'
        ? 'Uploading…'
        : phase === 'verifying'
          ? 'Verifying checksum…'
          : null

  const submitLabel =
    phase === 'authorizing'
      ? 'Authorizing…'
      : phase === 'uploading'
        ? `Uploading ${percent}%`
        : phase === 'verifying'
          ? 'Verifying…'
          : 'Upload & verify'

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
          onClick: () => {
            resetProgress()
            setOpen(true)
          },
          disabled: !canWrite || busy,
        }}
        selectionActions={
          canWrite
            ? (ids, clear) => (
                <button
                  type="button"
                  className="menu-link"
                  disabled={busy}
                  onClick={() => void purgeIds(ids, clear)}
                >
                  Delete selected
                </button>
              )
            : undefined
        }
      />
      {canWrite && staleCount > 0 ? (
        <p className="muted" style={{ marginTop: '0.75rem' }}>
          {staleCount} orphaned/failed/expired session(s). Select rows →{' '}
          <strong>Delete selected</strong>, or{' '}
          <button
            type="button"
            className="menu-link"
            disabled={busy}
            onClick={() => void purgeAllStale()}
          >
            Purge all stale
          </button>
          . Orphans are authorize sessions that never finished verify (failed R2 PUT, CORS, or
          Worker 100 MiB limit without presign).
        </p>
      ) : null}
      <CreateDialog
        title="Upload artifact"
        open={open}
        onClose={() => {
          if (busy) return
          resetProgress()
          setOpen(false)
        }}
        onSubmit={onUpload}
        submitLabel={submitLabel}
        busy={busy}
      >
        <p className="muted">
          Server-generated R2 keys; verify checksum before release attach. Large installers need
          R2 S3 API credentials (presigned PUT) and bucket CORS for this admin origin.
        </p>
        <label>
          Product
          <select
            value={productId}
            onChange={(e) => setProductId(e.target.value)}
            required
            disabled={busy}
          >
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
          <input
            type="file"
            onChange={(e) => setFile(e.target.files?.[0] ?? null)}
            required
            disabled={busy}
          />
        </label>
        {file && !busy ? (
          <p className="muted upload-file-meta">
            {file.name} · {formatBytes(file.size)}
          </p>
        ) : null}
        {phase !== 'idle' ? (
          <div className="upload-progress" aria-live="polite">
            <div className="upload-progress-meta">
              <span>{phaseLabel}</span>
              <span className="tabular-nums">
                {phase === 'uploading'
                  ? `${formatBytes(loaded)} / ${formatBytes(total)} · ${percent}%`
                  : phase === 'verifying'
                    ? '100%'
                    : '—'}
              </span>
            </div>
            <div
              className={`upload-progress-track${phase === 'uploading' ? ' active' : ''}${phase === 'verifying' ? ' verifying' : ''}`}
              role="progressbar"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={phase === 'authorizing' ? 0 : percent}
              aria-label="Upload progress"
            >
              <div
                className="upload-progress-fill"
                style={{
                  width:
                    phase === 'authorizing'
                      ? '18%'
                      : phase === 'verifying'
                        ? '100%'
                        : `${percent}%`,
                }}
              />
            </div>
          </div>
        ) : null}
      </CreateDialog>
    </>
  )
}
