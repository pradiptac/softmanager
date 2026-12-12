import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson } from '../api'
import type { Product, ReleaseItem } from '../types'

export function ReleasesPage() {
  const [releases, setReleases] = useState<ReleaseItem[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [version, setVersion] = useState('1.0.0')
  const [uploadId, setUploadId] = useState('')
  const [message, setMessage] = useState('')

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

  async function onCreate(e: FormEvent) {
    e.preventDefault()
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
    await load()
  }

  return (
    <div>
      <section className="panel">
        <h2>Create draft release</h2>
        <form className="stack" onSubmit={(e) => void onCreate(e)}>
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
          <button type="submit">Create draft release</button>
        </form>
        {message ? <p className="ok">{message}</p> : null}
      </section>
      <section className="panel">
        <h2>Releases</h2>
        <ul className="list">
          {releases.map((r) => (
            <li key={r.id} style={{ flexDirection: 'column', alignItems: 'stretch' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', gap: '0.75rem' }}>
                <span>
                  <strong>{r.version}</strong> · {r.platform}/{r.architecture} · {r.status}
                  {r.validated_at ? ' · validated' : ''}
                </span>
              </div>
              <div className="actions" style={{ marginTop: '0.5rem' }}>
                <input
                  placeholder="verified upload id"
                  value={uploadId}
                  onChange={(e) => setUploadId(e.target.value)}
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
                      res.ok
                        ? 'Release validated (manifest signed)'
                        : `Validate failed (${res.status})`,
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
                    await apiJson(`/api/v1/admin/releases/${r.id}/disable`, {
                      method: 'POST',
                    })
                    await load()
                  }}
                >
                  Disable
                </button>
              </div>
            </li>
          ))}
          {!releases.length ? <li className="muted">No releases yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
