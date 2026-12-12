import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'
import type { Customer, License, Product } from '../types'

export function LicensesPage() {
  const { me } = useAuth()
  const [licenses, setLicenses] = useState<License[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [customers, setCustomers] = useState<Customer[]>([])
  const [productId, setProductId] = useState('')
  const [customerId, setCustomerId] = useState('')
  const [licenseType, setLicenseType] = useState('lifetime_usage_expiring_updates')
  const [issuedKey, setIssuedKey] = useState<string | null>(null)
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const [l, p, c] = await Promise.all([
      apiJson<{ items: License[] }>('/api/v1/admin/licenses'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
      apiJson<{ items: Customer[] }>('/api/v1/admin/customers'),
    ])
    if (l.ok) setLicenses(l.data?.items ?? [])
    if (p.ok) setProducts(p.data?.items ?? [])
    if (c.ok) setCustomers(c.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onIssue(e: FormEvent) {
    e.preventDefault()
    setMessage('')
    setIssuedKey(null)
    const res = await apiJson<{ license_key?: string }>('/api/v1/admin/licenses', {
      method: 'POST',
      body: JSON.stringify({
        customer_id: customerId,
        product_id: productId,
        license_type: licenseType,
        activation_limit: 3,
      }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setIssuedKey(res.data?.license_key ?? null)
    setMessage('License issued — copy the key now; it will not be shown again.')
    await load()
  }

  async function licenseAction(id: string, action: string) {
    setMessage('')
    const res = await apiJson(`/api/v1/admin/licenses/${id}/${action}`, {
      method: 'POST',
      body: action === 'renew' ? '{}' : undefined,
    })
    if (!res.ok) {
      setMessage(`${action} failed (${res.status})`)
      return
    }
    setMessage(`License ${action} ok`)
    await load()
  }

  return (
    <div>
      <section className="panel">
        <h2>Issue license</h2>
        <form className="stack" onSubmit={(e) => void onIssue(e)}>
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
            Customer
            <select value={customerId} onChange={(e) => setCustomerId(e.target.value)} required>
              <option value="">Customer…</option>
              {customers.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.customer_code} — {c.company_name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Type
            <select value={licenseType} onChange={(e) => setLicenseType(e.target.value)}>
              <option value="perpetual">perpetual</option>
              <option value="subscription">subscription</option>
              <option value="trial">trial</option>
              <option value="lifetime_usage_expiring_updates">
                lifetime_usage_expiring_updates
              </option>
              <option value="device_limited">device_limited</option>
              <option value="user_limited">user_limited</option>
            </select>
          </label>
          <button type="submit" disabled={!me?.can_write_licenses}>
            Issue license
          </button>
        </form>
        {message ? <p className="ok">{message}</p> : null}
        {issuedKey ? (
          <p className="panel" style={{ marginTop: '0.75rem' }}>
            <strong>License key (once):</strong> <code>{issuedKey}</code>
          </p>
        ) : null}
      </section>
      <section className="panel">
        <h2>Licenses</h2>
        <ul className="list">
          {licenses.map((l) => (
            <li key={l.id}>
              <div>
                <strong>{l.license_key_hint}</strong> · {l.license_type} ·{' '}
                <span className="muted">{l.status}</span>
              </div>
              <div className="actions">
                <button type="button" onClick={() => void licenseAction(l.id, 'suspend')}>
                  Suspend
                </button>
                <button type="button" onClick={() => void licenseAction(l.id, 'resume')}>
                  Resume
                </button>
                <button type="button" onClick={() => void licenseAction(l.id, 'renew')}>
                  Renew
                </button>
                <button type="button" onClick={() => void licenseAction(l.id, 'revoke')}>
                  Revoke
                </button>
              </div>
            </li>
          ))}
          {!licenses.length ? <li className="muted">No licenses yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
