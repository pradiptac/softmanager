import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import { useAuth } from '../auth'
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
      res.ok
        ? 'Published active lease signing public key'
        : `Publish failed (${res.status})`,
    )
    await load()
  }

  return (
    <div>
      <section className="panel">
        <h2>Lease signing keys</h2>
        <p className="muted">Public keys only. Private seed stays in Worker secrets.</p>
        <div className="actions">
          <button type="button" disabled={!me?.can_write_licenses} onClick={() => void publish()}>
            Publish active key
          </button>
        </div>
        {message ? <p className="ok">{message}</p> : null}
        <ul className="list">
          {keys.map((k) => (
            <li key={k.key_id}>
              <div>
                <strong>{k.key_id}</strong> · {k.status} · {k.algorithm}
                <div className="muted" style={{ wordBreak: 'break-all' }}>
                  {k.public_key}
                </div>
              </div>
            </li>
          ))}
          {!keys.length ? <li className="muted">No keys published</li> : null}
        </ul>
      </section>
    </div>
  )
}
