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
import type { Product, ReleaseChannel, ReleaseItem } from '../types'

export function ReleasesPage() {
  const [releases, setReleases] = useState<ReleaseItem[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [version, setVersion] = useState('1.0.0')
  const [channelCode, setChannelCode] = useState('stable')
  const [mandatory, setMandatory] = useState(false)
  const [minVersion, setMinVersion] = useState('')
  const [rolloutPct, setRolloutPct] = useState('100')
  const [uploadId, setUploadId] = useState('')
  const [patchFileId, setPatchFileId] = useState('')
  const [fromVersion, setFromVersion] = useState('')
  const [baseHash, setBaseHash] = useState('')
  const [resultHash, setResultHash] = useState('')
  const [channels, setChannels] = useState<ReleaseChannel[]>([])
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [r, p, ch] = await Promise.all([
      apiJson<{ items: ReleaseItem[] }>('/api/v1/admin/releases'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
      apiJson<{ items: ReleaseChannel[] }>('/api/v1/admin/channels'),
    ])
    if (r.ok) setReleases(r.data?.items ?? [])
    if (p.ok) setProducts(p.data?.items ?? [])
    if (ch.ok) setChannels(ch.data?.items ?? [])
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
        channel_code: channelCode || 'stable',
        version,
        platform: 'windows',
        architecture: 'x86_64',
        mandatory,
        minimum_supported_version: minVersion || undefined,
        rollout_percentage: Number(rolloutPct) || 100,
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
            <button
              type="button"
              title="Archive this version; clients pick the next-newest published release."
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/releases/${r.id}/rollback`, {
                  method: 'POST',
                })
                setMessage(
                  res.ok
                    ? 'Rolled back (archived). Clients take the next-newest published release.'
                    : `Rollback failed (${res.status})`,
                )
                await load()
              }}
            >
              Rollback
            </button>
            <button
              type="button"
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/releases/${r.id}/rollout`, {
                  method: 'POST',
                  body: JSON.stringify({ paused: true, percentage: 0 }),
                })
                setMessage(res.ok ? 'Rollout paused' : `Pause failed (${res.status})`)
                await load()
              }}
            >
              Pause
            </button>
            <button
              type="button"
              onClick={async () => {
                if (!patchFileId || !fromVersion || !baseHash || !resultHash) {
                  setMessage('Fill patch file id, from version, and hashes to register a delta')
                  return
                }
                const res = await apiJson(`/api/v1/admin/releases/${r.id}/deltas`, {
                  method: 'POST',
                  body: JSON.stringify({
                    patch_file_id: patchFileId,
                    from_version: fromVersion,
                    base_artifact_hash: baseHash,
                    result_artifact_hash: resultHash,
                  }),
                })
                setMessage(res.ok ? 'Delta registered' : `Delta failed (${res.status})`)
              }}
            >
              Register delta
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
          Channel
          <select value={channelCode} onChange={(e) => setChannelCode(e.target.value)}>
            {[...new Set(channels.map((c) => c.channel_code))].map((code) => (
              <option key={code} value={code}>
                {code}
              </option>
            ))}
            {!channels.length ? <option value="stable">stable</option> : null}
          </select>
        </label>
        <label>
          Version
          <input value={version} onChange={(e) => setVersion(e.target.value)} required />
        </label>
        <label>
          <input
            type="checkbox"
            checked={mandatory}
            onChange={(e) => setMandatory(e.target.checked)}
          />{' '}
          Mandatory
        </label>
        <label>
          Minimum supported version
          <input value={minVersion} onChange={(e) => setMinVersion(e.target.value)} />
        </label>
        <label>
          Rollout %
          <input
            type="number"
            min={0}
            max={100}
            value={rolloutPct}
            onChange={(e) => setRolloutPct(e.target.value)}
          />
        </label>
      </CreateDialog>
      <p className="muted" style={{ marginTop: '0.75rem' }}>
        Register delta: CLI still generates the patch file; attach it as <code>differential_patch</code>{' '}
        then set patch file id / hashes above and click Register delta on a draft release.
      </p>
      <div className="row-actions" style={{ marginTop: '0.5rem' }}>
        <input
          placeholder="patch file id"
          value={patchFileId}
          onChange={(e) => setPatchFileId(e.target.value)}
        />
        <input
          placeholder="from version"
          value={fromVersion}
          onChange={(e) => setFromVersion(e.target.value)}
        />
        <input
          placeholder="base artifact hash"
          value={baseHash}
          onChange={(e) => setBaseHash(e.target.value)}
        />
        <input
          placeholder="result artifact hash"
          value={resultHash}
          onChange={(e) => setResultHash(e.target.value)}
        />
      </div>
    </>
  )
}
