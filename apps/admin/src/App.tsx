import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import './App.css'

type Health = { status: string; service: string; phase: string }
type Me = {
  admin_user_id: string
  roles: string[]
  can_write_licenses: boolean
  mfa_enabled?: boolean
}
type Product = { id: string; product_code: string; name: string; status: string }
type Customer = {
  id: string
  customer_code: string
  company_name: string
  status: string
}
type License = {
  id: string
  license_key_hint: string
  customer_id: string
  product_id: string
  license_type: string
  status: string
  activation_limit?: number
}
type Activation = {
  id: string
  license_id: string
  device_id: string
  device_name?: string
  os?: string
  status: string
  activated_at: string
  last_validated_at?: string
}
type SigningKey = {
  key_id: string
  public_key: string
  status: string
  algorithm: string
}
type UploadItem = {
  id: string
  file_name: string
  object_key: string
  status: string
  actual_sha256?: string
}
type ReleaseItem = {
  id: string
  version: string
  platform: string
  architecture: string
  status: string
  validated_at?: string
}
type AnalyticsSummary = {
  products: number
  customers: number
  licenses_by_status: { label: string; count: number }[]
  activations_active: number
  validations_ok_24h: number
  validation_failures_24h: number
  releases_by_channel: { label: string; count: number }[]
  download_authorizations_24h: number
  update_results_24h: number
  artifact_uploads: number
  notes: string[]
}
type AuditItem = {
  id: string
  action: string
  entity_type: string
  entity_id?: string
  created_at: string
  request_id?: string
}

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? 'http://127.0.0.1:8787'

export default function App() {
  const [health, setHealth] = useState<Health | null>(null)
  const [me, setMe] = useState<Me | null>(null)
  const [email, setEmail] = useState('admin@iotware.store')
  const [password, setPassword] = useState('')
  const [mfaCode, setMfaCode] = useState('')
  const [mfaPending, setMfaPending] = useState(false)
  const [mfaSetupRequired, setMfaSetupRequired] = useState(false)
  const [mfaSecret, setMfaSecret] = useState<string | null>(null)
  const [mfaOtpauth, setMfaOtpauth] = useState<string | null>(null)
  const [authError, setAuthError] = useState<string | null>(null)
  const [products, setProducts] = useState<Product[]>([])
  const [customers, setCustomers] = useState<Customer[]>([])
  const [licenses, setLicenses] = useState<License[]>([])
  const [activations, setActivations] = useState<Activation[]>([])
  const [signingKeys, setSigningKeys] = useState<SigningKey[]>([])
  const [uploads, setUploads] = useState<UploadItem[]>([])
  const [uploadProductId, setUploadProductId] = useState('')
  const [uploadFile, setUploadFile] = useState<File | null>(null)
  const [releases, setReleases] = useState<ReleaseItem[]>([])
  const [analytics, setAnalytics] = useState<AnalyticsSummary | null>(null)
  const [auditItems, setAuditItems] = useState<AuditItem[]>([])
  const [relVersion, setRelVersion] = useState('1.0.0')
  const [relUploadId, setRelUploadId] = useState('')
  const [productCode, setProductCode] = useState('')
  const [productName, setProductName] = useState('')
  const [customerCode, setCustomerCode] = useState('')
  const [companyName, setCompanyName] = useState('')
  const [issueProductId, setIssueProductId] = useState('')
  const [issueCustomerId, setIssueCustomerId] = useState('')
  const [issueType, setIssueType] = useState('lifetime_usage_expiring_updates')
  const [issuedKey, setIssuedKey] = useState<string | null>(null)
  const [filterLicenseId, setFilterLicenseId] = useState('')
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

  async function loadActivations(licenseId?: string) {
    const q = licenseId ? `?license_id=${encodeURIComponent(licenseId)}` : ''
    const res = await fetch(`${API_BASE}/api/v1/admin/activations${q}`, {
      credentials: 'include',
    })
    if (res.ok) setActivations((await res.json()).items ?? [])
  }

  async function loadCatalog() {
    const [p, c, l] = await Promise.all([
      fetch(`${API_BASE}/api/v1/admin/products`, { credentials: 'include' }),
      fetch(`${API_BASE}/api/v1/admin/customers`, { credentials: 'include' }),
      fetch(`${API_BASE}/api/v1/admin/licenses`, { credentials: 'include' }),
    ])
    if (p.ok) setProducts((await p.json()).items ?? [])
    if (c.ok) setCustomers((await c.json()).items ?? [])
    if (l.ok) setLicenses((await l.json()).items ?? [])
    await loadActivations(filterLicenseId || undefined)
    const keys = await fetch(`${API_BASE}/api/v1/admin/signing-keys`, {
      credentials: 'include',
    })
    if (keys.ok) setSigningKeys((await keys.json()).items ?? [])
    const ups = await fetch(`${API_BASE}/api/v1/admin/uploads`, {
      credentials: 'include',
    })
    if (ups.ok) setUploads((await ups.json()).items ?? [])
    const rel = await fetch(`${API_BASE}/api/v1/admin/releases`, {
      credentials: 'include',
    })
    if (rel.ok) setReleases((await rel.json()).items ?? [])
    const an = await fetch(`${API_BASE}/api/v1/admin/analytics/summary`, {
      credentials: 'include',
    })
    if (an.ok) setAnalytics(await an.json())
    const au = await fetch(`${API_BASE}/api/v1/admin/audit?limit=25`, {
      credentials: 'include',
    })
    if (au.ok) setAuditItems((await au.json()).items ?? [])
  }

  async function uploadArtifact(e: FormEvent) {
    e.preventDefault()
    if (!uploadFile || !uploadProductId) return
    setMessage(null)
    const auth = await fetch(`${API_BASE}/api/v1/admin/uploads/authorize`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        product_id: uploadProductId,
        file_name: uploadFile.name,
        content_type: uploadFile.type || 'application/octet-stream',
        expected_size: uploadFile.size,
      }),
    })
    if (!auth.ok) {
      setMessage(`Authorize upload failed (${auth.status})`)
      return
    }
    const session = await auth.json()
    if (session.mode === 'presigned' && session.upload_url) {
      const put = await fetch(session.upload_url, {
        method: 'PUT',
        headers: {
          'content-type': uploadFile.type || 'application/octet-stream',
        },
        body: uploadFile,
      })
      if (!put.ok) {
        setMessage(`Direct R2 PUT failed (${put.status})`)
        return
      }
    } else if (session.worker_upload_path && session.upload_token) {
      const put = await fetch(`${API_BASE}${session.worker_upload_path}`, {
        method: 'PUT',
        headers: { Authorization: `Bearer ${session.upload_token}` },
        body: uploadFile,
      })
      if (!put.ok) {
        setMessage(`Worker upload failed (${put.status})`)
        return
      }
    } else {
      setMessage('Authorize response missing upload mode')
      return
    }
    const done = await fetch(
      `${API_BASE}/api/v1/admin/uploads/${session.upload_id}/complete`,
      { method: 'POST', credentials: 'include' },
    )
    if (!done.ok) {
      setMessage(`Complete failed (${done.status})`)
      return
    }
    const verified = await done.json()
    setMessage(`Verified upload ${verified.object_key} (${verified.sha256?.slice(0, 12)}…)`)
    setUploadFile(null)
    await loadCatalog()
  }

  useEffect(() => {
    void refreshHealth()
    void refreshMe().then(() => loadCatalog())
  }, [])

  async function onLogin(e: FormEvent) {
    e.preventDefault()
    setAuthError(null)
    setMfaPending(false)
    setMfaSetupRequired(false)
    setMfaSecret(null)
    setMfaOtpauth(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/login`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ email, password }),
    })
    const body = await res.json().catch(() => null)
    if (!res.ok) {
      setAuthError(body?.error?.message ?? `HTTP ${res.status}`)
      return
    }
    if (body?.mfa_required) {
      setMfaPending(true)
      return
    }
    if (body?.mfa_setup_required) {
      setMfaSetupRequired(true)
      await refreshMe()
      return
    }
    await refreshMe()
    await loadCatalog()
  }

  async function onMfaVerify(e: FormEvent) {
    e.preventDefault()
    setAuthError(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/mfa/verify`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ code: mfaCode }),
    })
    if (!res.ok) {
      const body = await res.json().catch(() => null)
      setAuthError(body?.error?.message ?? `HTTP ${res.status}`)
      return
    }
    setMfaPending(false)
    setMfaCode('')
    await refreshMe()
    await loadCatalog()
  }

  async function startMfaSetup() {
    setAuthError(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/mfa/setup`, {
      method: 'POST',
      credentials: 'include',
    })
    const body = await res.json().catch(() => null)
    if (!res.ok) {
      setAuthError(body?.error?.message ?? `HTTP ${res.status}`)
      return
    }
    setMfaSecret(body.secret)
    setMfaOtpauth(body.otpauth_url)
    setMfaSetupRequired(true)
  }

  async function onMfaConfirm(e: FormEvent) {
    e.preventDefault()
    setAuthError(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/auth/mfa/confirm`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ code: mfaCode }),
    })
    if (!res.ok) {
      const body = await res.json().catch(() => null)
      setAuthError(body?.error?.message ?? `HTTP ${res.status}`)
      return
    }
    setMfaSetupRequired(false)
    setMfaSecret(null)
    setMfaOtpauth(null)
    setMfaCode('')
    setMessage('MFA enrolled')
    await refreshMe()
    await loadCatalog()
  }

  async function onLogout() {
    await fetch(`${API_BASE}/api/v1/admin/auth/logout`, {
      method: 'POST',
      credentials: 'include',
    })
    setMe(null)
    setMfaPending(false)
    setMfaSetupRequired(false)
    setMfaSecret(null)
    setMfaOtpauth(null)
    setProducts([])
    setCustomers([])
    setLicenses([])
    setIssuedKey(null)
  }

  async function createProduct(e: FormEvent) {
    e.preventDefault()
    setMessage(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/products`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ product_code: productCode, name: productName }),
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

  async function issueLicense(e: FormEvent) {
    e.preventDefault()
    setMessage(null)
    setIssuedKey(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/licenses`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        customer_id: issueCustomerId,
        product_id: issueProductId,
        license_type: issueType,
        activation_limit: 3,
      }),
    })
    if (!res.ok) {
      setMessage(`License issue failed (${res.status})`)
      return
    }
    const data = await res.json()
    setIssuedKey(data.license_key)
    setMessage('License issued — copy the key now; it will not be shown again.')
    await loadCatalog()
  }

  async function deactivateActivation(id: string) {
    setMessage(null)
    const res = await fetch(
      `${API_BASE}/api/v1/admin/activations/${id}/deactivate`,
      { method: 'POST', credentials: 'include' },
    )
    if (!res.ok) {
      setMessage(`Deactivate failed (${res.status})`)
      return
    }
    setMessage('Activation deactivated')
    await loadActivations(filterLicenseId || undefined)
  }

  async function licenseAction(id: string, action: string) {
    setMessage(null)
    const res = await fetch(`${API_BASE}/api/v1/admin/licenses/${id}/${action}`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: action === 'renew' ? '{}' : undefined,
    })
    if (!res.ok) {
      setMessage(`${action} failed (${res.status})`)
      return
    }
    setMessage(`License ${action} ok`)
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
          Issue and manage licenses with separate usage and update entitlements.
          Plaintext keys are shown only once at issuance.
        </p>

        {mfaPending ? (
          <form className="panel" onSubmit={onMfaVerify}>
            <h2>MFA verification</h2>
            <p className="muted">Enter the 6-digit code from your authenticator.</p>
            <label>
              Code
              <input
                value={mfaCode}
                onChange={(e) => setMfaCode(e.target.value)}
                inputMode="numeric"
                autoComplete="one-time-code"
                required
              />
            </label>
            {authError && <p className="warn">{authError}</p>}
            <button type="submit">Verify</button>
          </form>
        ) : !me ? (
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
        ) : mfaSetupRequired ? (
          <section className="panel">
            <h2>Enroll MFA</h2>
            <p className="muted">
              Privileged administrators must enable TOTP before using admin APIs.
            </p>
            {!mfaSecret ? (
              <button type="button" onClick={() => void startMfaSetup()}>
                Generate authenticator secret
              </button>
            ) : (
              <>
                <p className="ok">
                  Secret: <code>{mfaSecret}</code>
                </p>
                {mfaOtpauth && (
                  <p className="muted" style={{ wordBreak: 'break-all' }}>
                    {mfaOtpauth}
                  </p>
                )}
                <form className="stack" onSubmit={onMfaConfirm}>
                  <label>
                    Code from authenticator
                    <input
                      value={mfaCode}
                      onChange={(e) => setMfaCode(e.target.value)}
                      inputMode="numeric"
                      autoComplete="one-time-code"
                      required
                    />
                  </label>
                  <button type="submit">Confirm MFA</button>
                </form>
              </>
            )}
            {authError && <p className="warn">{authError}</p>}
            <button type="button" onClick={() => void onLogout()}>
              Sign out
            </button>
          </section>
        ) : (
          <>
            {analytics && (
              <section className="panel">
                <h2>Operations</h2>
                <ul className="list">
                  <li>
                    Products {analytics.products} · Customers {analytics.customers} ·
                    Active activations {analytics.activations_active} · Uploads{' '}
                    {analytics.artifact_uploads}
                  </li>
                  <li>
                    Validations (24h) ok {analytics.validations_ok_24h} · failures{' '}
                    {analytics.validation_failures_24h}
                  </li>
                  <li>
                    Downloads (24h) {analytics.download_authorizations_24h} · Update
                    results {analytics.update_results_24h}
                  </li>
                  <li>
                    Licenses:{' '}
                    {analytics.licenses_by_status
                      .map((s) => `${s.label}=${s.count}`)
                      .join(', ') || 'none'}
                  </li>
                  <li>
                    Published by channel:{' '}
                    {analytics.releases_by_channel
                      .map((s) => `${s.label}=${s.count}`)
                      .join(', ') || 'none'}
                  </li>
                </ul>
                <p className="muted">{analytics.notes[0]}</p>
              </section>
            )}

            <section className="panel">
              <h2>Audit</h2>
              <ul className="list">
                {auditItems.map((a) => (
                  <li key={a.id}>
                    {a.created_at} · {a.action} · {a.entity_type}
                    {a.entity_id ? ` · ${a.entity_id}` : ''}
                  </li>
                ))}
                {auditItems.length === 0 && (
                  <li className="muted">No audit events yet</li>
                )}
              </ul>
              <button
                type="button"
                onClick={async () => {
                  const res = await fetch(
                    `${API_BASE}/api/v1/admin/audit/export`,
                    { credentials: 'include' },
                  )
                  setMessage(
                    res.ok
                      ? 'Audit export ready (payloads redacted)'
                      : `Export failed (${res.status})`,
                  )
                }}
              >
                Export audit (redacted)
              </button>
            </section>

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
            {issuedKey && (
              <p className="panel">
                <strong>License key (once):</strong> <code>{issuedKey}</code>
              </p>
            )}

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
                </ul>
              </div>
            </section>

            <section className="panel">
              <h2>Licenses</h2>
              <form className="stack" onSubmit={issueLicense}>
                <select
                  value={issueProductId}
                  onChange={(e) => setIssueProductId(e.target.value)}
                  required
                >
                  <option value="">Product…</option>
                  {products.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.product_code}
                    </option>
                  ))}
                </select>
                <select
                  value={issueCustomerId}
                  onChange={(e) => setIssueCustomerId(e.target.value)}
                  required
                >
                  <option value="">Customer…</option>
                  {customers.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.customer_code} — {c.company_name}
                    </option>
                  ))}
                </select>
                <select
                  value={issueType}
                  onChange={(e) => setIssueType(e.target.value)}
                >
                  <option value="perpetual">perpetual</option>
                  <option value="subscription">subscription</option>
                  <option value="trial">trial</option>
                  <option value="lifetime_usage_expiring_updates">
                    lifetime_usage_expiring_updates
                  </option>
                  <option value="device_limited">device_limited</option>
                  <option value="user_limited">user_limited</option>
                </select>
                <button type="submit" disabled={!me.can_write_licenses}>
                  Issue license
                </button>
              </form>
              <ul className="list">
                {licenses.map((l) => (
                  <li key={l.id}>
                    <div>
                      <strong>{l.license_key_hint}</strong> · {l.license_type} ·{' '}
                      <span className="muted">{l.status}</span>
                    </div>
                    <div className="actions">
                      <button
                        type="button"
                        onClick={() => void licenseAction(l.id, 'suspend')}
                      >
                        Suspend
                      </button>
                      <button
                        type="button"
                        onClick={() => void licenseAction(l.id, 'resume')}
                      >
                        Resume
                      </button>
                      <button
                        type="button"
                        onClick={() => void licenseAction(l.id, 'renew')}
                      >
                        Renew
                      </button>
                      <button
                        type="button"
                        onClick={() => void licenseAction(l.id, 'revoke')}
                      >
                        Revoke
                      </button>
                    </div>
                  </li>
                ))}
                {licenses.length === 0 && (
                  <li className="muted">No licenses yet</li>
                )}
              </ul>
            </section>

            <section className="panel">
              <h2>Activations</h2>
              <div className="stack">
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
              </div>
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
                      {a.status === 'active' && (
                        <button
                          type="button"
                          onClick={() => void deactivateActivation(a.id)}
                          disabled={!me.can_write_licenses}
                        >
                          Deactivate
                        </button>
                      )}
                    </div>
                  </li>
                ))}
                {activations.length === 0 && (
                  <li className="muted">No activations yet</li>
                )}
              </ul>
            </section>

            <section className="panel">
              <h2>Lease signing keys</h2>
              <p className="muted">
                Public keys only. Private seed stays in Worker secrets.
              </p>
              <div className="actions">
                <button
                  type="button"
                  disabled={!me.can_write_licenses}
                  onClick={async () => {
                    const res = await fetch(
                      `${API_BASE}/api/v1/admin/signing-keys/publish`,
                      { method: 'POST', credentials: 'include' },
                    )
                    setMessage(
                      res.ok
                        ? 'Published active lease signing public key'
                        : `Publish failed (${res.status})`,
                    )
                    await loadCatalog()
                  }}
                >
                  Publish active key
                </button>
              </div>
              <ul className="list">
                {signingKeys.map((k) => (
                  <li key={k.key_id}>
                    <div>
                      <strong>{k.key_id}</strong> · {k.status} · {k.algorithm}
                      <div className="muted" style={{ wordBreak: 'break-all' }}>
                        {k.public_key}
                      </div>
                    </div>
                  </li>
                ))}
                {signingKeys.length === 0 && (
                  <li className="muted">No keys published</li>
                )}
              </ul>
            </section>

            <section className="panel">
              <h2>Artifact uploads</h2>
              <p className="muted">
                Server-generated R2 keys; verify checksum before release attach.
              </p>
              <form className="stack" onSubmit={uploadArtifact}>
                <select
                  value={uploadProductId}
                  onChange={(e) => setUploadProductId(e.target.value)}
                  required
                >
                  <option value="">Product…</option>
                  {products.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.product_code}
                    </option>
                  ))}
                </select>
                <input
                  type="file"
                  onChange={(e) => setUploadFile(e.target.files?.[0] ?? null)}
                  required
                />
                <button type="submit" disabled={!me.can_write_licenses}>
                  Upload &amp; verify
                </button>
              </form>
              <ul className="list">
                {uploads.map((u) => (
                  <li key={u.id}>
                    <strong>{u.file_name}</strong> · {u.status}
                    <div className="muted" style={{ wordBreak: 'break-all' }}>
                      {u.object_key}
                      {u.actual_sha256 ? ` · ${u.actual_sha256.slice(0, 16)}…` : ''}
                    </div>
                  </li>
                ))}
                {uploads.length === 0 && (
                  <li className="muted">No uploads yet</li>
                )}
              </ul>
            </section>

            <section className="panel">
              <h2>Releases</h2>
              <form
                className="stack"
                onSubmit={async (e) => {
                  e.preventDefault()
                  if (!uploadProductId) return
                  const res = await fetch(`${API_BASE}/api/v1/admin/releases`, {
                    method: 'POST',
                    credentials: 'include',
                    headers: { 'content-type': 'application/json' },
                    body: JSON.stringify({
                      product_id: uploadProductId,
                      channel_code: 'stable',
                      version: relVersion,
                      platform: 'windows',
                      architecture: 'x86_64',
                      rollout_percentage: 100,
                    }),
                  })
                  setMessage(
                    res.ok
                      ? `Release draft created`
                      : `Create release failed (${res.status})`,
                  )
                  await loadCatalog()
                }}
              >
                <input
                  value={relVersion}
                  onChange={(e) => setRelVersion(e.target.value)}
                  placeholder="Version"
                  required
                />
                <button type="submit">Create draft release</button>
              </form>
              <ul className="list">
                {releases.map((r) => (
                  <li key={r.id}>
                    <div>
                      <strong>
                        {r.version}
                      </strong>{' '}
                      · {r.platform}/{r.architecture} · {r.status}
                      {r.validated_at ? ' · validated' : ''}
                    </div>
                    <div className="actions">
                      <input
                        placeholder="verified upload id"
                        value={relUploadId}
                        onChange={(e) => setRelUploadId(e.target.value)}
                      />
                      <button
                        type="button"
                        onClick={async () => {
                          await fetch(
                            `${API_BASE}/api/v1/admin/releases/${r.id}/files`,
                            {
                              method: 'POST',
                              credentials: 'include',
                              headers: { 'content-type': 'application/json' },
                              body: JSON.stringify({ upload_id: relUploadId }),
                            },
                          )
                          await loadCatalog()
                        }}
                      >
                        Attach
                      </button>
                      <button
                        type="button"
                        onClick={async () => {
                          const res = await fetch(
                            `${API_BASE}/api/v1/admin/releases/${r.id}/validate`,
                            { method: 'POST', credentials: 'include' },
                          )
                          setMessage(
                            res.ok
                              ? 'Release validated (manifest signed)'
                              : `Validate failed (${res.status})`,
                          )
                          await loadCatalog()
                        }}
                      >
                        Validate
                      </button>
                      <button
                        type="button"
                        onClick={async () => {
                          const res = await fetch(
                            `${API_BASE}/api/v1/admin/releases/${r.id}/publish`,
                            { method: 'POST', credentials: 'include' },
                          )
                          setMessage(
                            res.ok
                              ? 'Release published'
                              : `Publish failed (${res.status})`,
                          )
                          await loadCatalog()
                        }}
                      >
                        Publish
                      </button>
                      <button
                        type="button"
                        onClick={async () => {
                          await fetch(
                            `${API_BASE}/api/v1/admin/releases/${r.id}/disable`,
                            { method: 'POST', credentials: 'include' },
                          )
                          await loadCatalog()
                        }}
                      >
                        Disable
                      </button>
                    </div>
                  </li>
                ))}
                {releases.length === 0 && (
                  <li className="muted">No releases yet</li>
                )}
              </ul>
            </section>
          </>
        )}
      </main>
    </div>
  )
}
