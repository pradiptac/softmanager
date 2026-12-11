import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import './App.css'

type Health = { status: string; service: string; phase: string }
type Me = { admin_user_id: string; roles: string[]; can_write_licenses: boolean }
type Product = {
  id: string
  product_code: string
  name: string
  status: string
}
type Customer = {
  id: string
  customer_code: string
  company_name: string
  email?: string
  status: string
}

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? 'http://127.0.0.1:8787'

export default function App() {
  const [health, setHealth] = useState<Health | null>(null)
  const [me, setMe] = useState<Me | null>(null)
  const [email, setEmail] = useState('admin@example.test')
  const [password, setPassword] = useState('ChangeMe-Dev-Only!')
  const [authError, setAuthError] = useState<string | null>(null)
  const [products, setProducts] = useState<Product[]>([])
  const [customers, setCustomers] = useState<Customer[]>([])
  const [productCode, setProductCode] = useState('')
  const [productName, setProductName] = useState('')
  const [customerCode, setCustomerCode] = useState('')
  const [companyName, setCompanyName] = useState('')
  const [message, setMessage] = useState<string | null>(null)

  async function refreshHealth() {
    try {
      const res = await fetch(`${API_BASE}/health`)
      if (res.ok) setHealth(await res.json())
    } catch {
      setHealth(null)
    }
  }

  async function refreshMe() {
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/me`, {
      credentials: 'include',
    })
    if (res.ok) setMe(await res.json())
    else setMe(null)
  }

  async function loadCatalog() {
    const [p, c] = await Promise.all([
      fetch(`${API_BASE}/api/v1/admin/products`, { credentials: 'include' }),
      fetch(`${API_BASE}/api/v1/admin/customers`, { credentials: 'include' }),
    ])
    if (p.ok) {
      const data = await p.json()
      setProducts(data.items ?? [])
    }
    if (c.ok) {
      const data = await c.json()
      setCustomers(data.items ?? [])
    }
  }

  useEffect(() => {
    void refreshHealth()
    void refreshMe().then(() => loadCatalog())
  }, [])

  async function onLogin(e: FormEvent) {
    e.preventDefault()
    setAuthError(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/login`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ email, password }),
    })
    if (!res.ok) {
      const body = await res.json().catch(() => null)
      setAuthError(body?.error?.message ?? `HTTP ${res.status}`)
      return
    }
    await refreshMe()
    await loadCatalog()
  }

  async function onLogout() {
    await fetch(`${API_BASE}/api/v1/admin/auth/logout`, {
      method: 'POST',
      credentials: 'include',
    })
    setMe(null)
    setProducts([])
    setCustomers([])
  }

  async function createProduct(e: FormEvent) {
    e.preventDefault()
    setMessage(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/products`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        product_code: productCode,
        name: productName,
      }),
    })
    if (!res.ok) {
      setMessage(`Product create failed (${res.status})`)
      return
    }
    setProductCode('')
    setProductName('')
    setMessage('Product created')
    await loadCatalog()
  }

  async function createCustomer(e: FormEvent) {
    e.preventDefault()
    setMessage(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/customers`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        customer_code: customerCode,
        company_name: companyName,
      }),
    })
    if (!res.ok) {
      setMessage(`Customer create failed (${res.status})`)
      return
    }
    setCustomerCode('')
    setCompanyName('')
    setMessage('Customer created')
    await loadCatalog()
  }

  return (
    <div className="shell">
      <header className="top">
        <p className="brand">Softmanager</p>
        <p className="env">
          Admin · phase {health?.phase ?? '…'} · {API_BASE}
        </p>
      </header>

      <main className="content">
        <h1>Licenses &amp; updates control plane</h1>
        <p className="lede">
          Phase 5 foundation screens for products and customers. Server-side
          auth and permissions are required for every mutation.
        </p>

        {!me ? (
          <form className="panel" onSubmit={onLogin}>
            <h2>Sign in</h2>
            <label>
              Email
              <input
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                autoComplete="username"
              />
            </label>
            <label>
              Password
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                autoComplete="current-password"
              />
            </label>
            {authError && <p className="warn">{authError}</p>}
            <button type="submit">Sign in</button>
          </form>
        ) : (
          <>
            <div className="panel row">
              <div>
                <p className="label">Signed in</p>
                <p>
                  {me.admin_user_id} · {me.roles.join(', ')}
                </p>
              </div>
              <button type="button" onClick={() => void onLogout()}>
                Sign out
              </button>
            </div>

            {message && <p className="ok">{message}</p>}

            <section className="grid">
              <div className="panel">
                <h2>Products</h2>
                <form className="stack" onSubmit={createProduct}>
                  <input
                    placeholder="Product code"
                    value={productCode}
                    onChange={(e) => setProductCode(e.target.value)}
                    required
                  />
                  <input
                    placeholder="Name"
                    value={productName}
                    onChange={(e) => setProductName(e.target.value)}
                    required
                  />
                  <button type="submit">Create product</button>
                </form>
                <ul className="list">
                  {products.map((p) => (
                    <li key={p.id}>
                      <strong>{p.product_code}</strong> — {p.name}{' '}
                      <span className="muted">({p.status})</span>
                    </li>
                  ))}
                  {products.length === 0 && (
                    <li className="muted">No products yet</li>
                  )}
                </ul>
              </div>

              <div className="panel">
                <h2>Customers</h2>
                <form className="stack" onSubmit={createCustomer}>
                  <input
                    placeholder="Customer code"
                    value={customerCode}
                    onChange={(e) => setCustomerCode(e.target.value)}
                    required
                  />
                  <input
                    placeholder="Company name"
                    value={companyName}
                    onChange={(e) => setCompanyName(e.target.value)}
                    required
                  />
                  <button type="submit">Create customer</button>
                </form>
                <ul className="list">
                  {customers.map((c) => (
                    <li key={c.id}>
                      <strong>{c.customer_code}</strong> — {c.company_name}{' '}
                      <span className="muted">({c.status})</span>
                    </li>
                  ))}
                  {customers.length === 0 && (
                    <li className="muted">No customers yet</li>
                  )}
                </ul>
              </div>
            </section>
          </>
        )}
      </main>
    </div>
  )
}
