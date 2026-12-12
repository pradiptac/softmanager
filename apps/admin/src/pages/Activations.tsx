import { useCallback, useEffect, useState } from 'react'
import { apiJson } from '../api'
import { useAuth } from '../auth'
import type { Activation, License } from '../types'

export function ActivationsPage() {
  const { me } = useAuth()
  const [activations, setActivations] = useState<Activation[]>([])
  const [licenses, setLicenses] = useState<License[]>([])
  const [filterLicenseId, setFilterLicenseId] = useState('')
  const [message, setMessage] = useState('')

  const loadLicenses = useCallback(async () => {
    const res = await apiJson<{ items: License[] }>('/api/v1/admin/licenses')
    if (res.ok) setLicenses(res.data?.items ?? [])
  }, [])

  const loadActivations = useCallback(async (licenseId?: string) => {
    const q = licenseId ? `?license_id=${encodeURIComponent(licenseId)}` : ''
    const res = await apiJson<{ items: Activation[] }>(`/api/v1/admin/activations${q}`)
    if (res.ok) setActivations(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void loadLicenses()
    void loadActivations()
  }, [loadLicenses, loadActivations])

  async function deactivate(id: string) {
    setMessage('')
    const res = await apiJson(`/api/v1/admin/activations/${id}/deactivate`, {
      method: 'POST',
    })
    if (!res.ok) {
      setMessage(`Deactivate failed (${res.status})`)
      return
    }
    setMessage('Activation deactivated')
    await loadActivations(filterLicenseId || undefined)
  }

  return (
    <div>
      <section className="panel">
        <h2>Filter</h2>
        <label>
          License
          <select
            value={filterLicenseId}
            onChange={(e) => {
              const v = e.target.value
              setFilterLicenseId(v)
              void loadActivations(v || undefined)
            }}
          >
            <option value="">All licenses</option>
            {licenses.map((l) => (
              <option key={l.id} value={l.id}>
                {l.license_key_hint} ({l.status})
              </option>
            ))}
          </select>
        </label>
        {message ? <p className="ok">{message}</p> : null}
      </section>
      <section className="panel">
        <h2>Activations</h2>
        <ul className="list">
          {activations.map((a) => (
            <li key={a.id}>
              <div>
                <strong>{a.device_id}</strong>{' '}
                <span className="muted">
                  {a.device_name || a.os || 'device'} · {a.status}
                </span>
              </div>
              <div className="actions">
                {a.status === 'active' ? (
                  <button
                    type="button"
                    onClick={() => void deactivate(a.id)}
                    disabled={!me?.can_write_licenses}
                  >
                    Deactivate
                  </button>
                ) : null}
              </div>
            </li>
          ))}
          {!activations.length ? <li className="muted">No activations yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
