import { useCallback, useEffect, useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  CreateDialog,
  Dialog,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Customer, License, LicensePlan, Product } from '../types'

export function LicensesPage() {
  const { me } = useAuth()
  const [licenses, setLicenses] = useState<License[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [customers, setCustomers] = useState<Customer[]>([])
  const [plans, setPlans] = useState<LicensePlan[]>([])
  const [productId, setProductId] = useState('')
  const [customerId, setCustomerId] = useState('')
  const [planId, setPlanId] = useState('')
  const [licenseType, setLicenseType] = useState('subscription')
  const [seats, setSeats] = useState('1')
  const [durationDays, setDurationDays] = useState('')
  const [issuedKey, setIssuedKey] = useState<string | null>(null)
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)
  const [detail, setDetail] = useState<License | null>(null)

  const load = useCallback(async () => {
    const [l, p, c, pl] = await Promise.all([
      apiJson<{ items: License[] }>('/api/v1/admin/licenses'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
      apiJson<{ items: Customer[] }>('/api/v1/admin/customers'),
      apiJson<{ items: LicensePlan[] }>('/api/v1/admin/license-plans'),
    ])
    if (l.ok) setLicenses(l.data?.items ?? [])
    if (p.ok) setProducts(p.data?.items ?? [])
    if (c.ok) setCustomers(c.data?.items ?? [])
    if (pl.ok) setPlans(pl.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  const productPlans = useMemo(
    () => plans.filter((p) => !productId || p.product_id === productId),
    [plans, productId],
  )

  useEffect(() => {
    const plan = plans.find((p) => p.id === planId)
    if (!plan) return
    setLicenseType(plan.license_model)
    if (plan.default_activation_limit != null) setSeats(String(plan.default_activation_limit))
    if (plan.default_duration_days != null) setDurationDays(String(plan.default_duration_days))
    if (!productId) setProductId(plan.product_id)
  }, [planId, plans, productId])

  async function onIssue(_e: FormEvent) {
    setMessage('')
    setIssuedKey(null)
    const body: Record<string, unknown> = {
      customer_id: customerId,
      product_id: productId,
      license_type: licenseType,
    }
    if (planId) body.license_plan_id = planId
    const n = Number(seats)
    if (seats.trim() && Number.isFinite(n)) body.activation_limit = n
    const res = await apiJson<{ license_key?: string }>('/api/v1/admin/licenses', {
      method: 'POST',
      body: JSON.stringify(body),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setIssuedKey(res.data?.license_key ?? null)
    setMessage('License issued — copy the key now; it will not be shown again.')
    setOpen(false)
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

  async function openDetail(id: string) {
    const res = await apiJson<License>(`/api/v1/admin/licenses/${id}`)
    if (res.ok && res.data) setDetail(res.data)
  }

  const productCode = (id: string) => products.find((p) => p.id === id)?.product_code ?? id.slice(0, 8)
  const customerCode = (id: string) =>
    customers.find((c) => c.id === id)?.customer_code ?? id.slice(0, 8)

  const columns: ColumnDef<License>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => (
        <Linkish>
          <button type="button" onClick={() => void openDetail(r.id)}>
            {r.id.slice(0, 8)}
          </button>
        </Linkish>
      ),
      value: (r) => r.id,
    },
    {
      id: 'hint',
      header: 'key',
      primary: true,
      cell: (r) => r.license_key_hint,
      value: (r) => r.license_key_hint,
    },
    {
      id: 'product',
      header: 'product',
      cell: (r) => productCode(r.product_id),
      value: (r) => productCode(r.product_id),
    },
    {
      id: 'customer',
      header: 'customer',
      cell: (r) => customerCode(r.customer_id),
      value: (r) => customerCode(r.customer_id),
    },
    {
      id: 'type',
      header: 'type',
      cell: (r) => <Badge>{r.license_type}</Badge>,
      value: (r) => r.license_type,
    },
    {
      id: 'status',
      header: 'status',
      cell: (r) => <Badge tone={statusTone(r.status)}>{r.status}</Badge>,
      value: (r) => r.status,
    },
    {
      id: 'active',
      header: 'active',
      cell: (r) => <StatusCheck active={r.status.toLowerCase() === 'active'} />,
      value: (r) => (r.status.toLowerCase() === 'active' ? 1 : 0),
    },
    {
      id: 'seats',
      header: 'seats',
      align: 'right',
      cell: (r) => <Muted>{r.activation_limit ?? '—'}</Muted>,
      value: (r) => r.activation_limit ?? 0,
    },
  ]

  const filters: FilterDef<License>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(licenses.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
    {
      id: 'type',
      label: 'Type',
      options: [...new Set(licenses.map((i) => i.license_type))].map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.license_type,
    },
  ]

  return (
    <>
      {issuedKey ? (
        <p className="panel" style={{ marginBottom: '0.75rem' }}>
          <strong>License key (once):</strong> <code>{issuedKey}</code>
        </p>
      ) : null}
      <ResourceTable
        resourceKey="licenses"
        crumbs={['Licensing', 'Licenses']}
        rows={licenses}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search licenses..."
        message={message}
        primaryAction={{
          label: 'New license',
          onClick: () => setOpen(true),
          disabled: !me?.can_write_licenses,
        }}
        rowActions={(r) => (
          <div className="row-actions">
            <button type="button" onClick={() => void openDetail(r.id)}>
              Detail
            </button>
            <button type="button" onClick={() => void licenseAction(r.id, 'suspend')}>
              Suspend
            </button>
            <button type="button" onClick={() => void licenseAction(r.id, 'resume')}>
              Resume
            </button>
            <button type="button" onClick={() => void licenseAction(r.id, 'renew')}>
              Renew
            </button>
            <button type="button" onClick={() => void licenseAction(r.id, 'revoke')}>
              Revoke
            </button>
          </div>
        )}
      />
      <CreateDialog
        title="Issue license"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onIssue}
        submitLabel="Issue license"
      >
        <label>
          Product
          <select
            value={productId}
            onChange={(e) => {
              setProductId(e.target.value)
              setPlanId('')
            }}
            required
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
          Plan
          <select value={planId} onChange={(e) => setPlanId(e.target.value)}>
            <option value="">Manual (no plan)</option>
            {productPlans.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name} ({p.license_model})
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
                {c.email ? ` (${c.email})` : ''}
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
            <option value="lifetime_usage_expiring_updates">lifetime_usage_expiring_updates</option>
            <option value="device_limited">device_limited</option>
            <option value="user_limited">user_limited</option>
            <option value="concurrent">concurrent</option>
          </select>
        </label>
        <label>
          Seats / sessions
          <input type="number" min={0} value={seats} onChange={(e) => setSeats(e.target.value)} />
        </label>
        {durationDays ? <Muted>Plan duration: {durationDays} days</Muted> : null}
      </CreateDialog>
      {detail ? (
        <Dialog title="License entitlements" onClose={() => setDetail(null)}>
          <div className="stack">
            <p>
              <strong>Type</strong> {detail.license_type} · <strong>status</strong> {detail.status}
            </p>
            <p>
              <strong>Seats</strong> {detail.activation_limit ?? '—'} · <strong>users</strong>{' '}
              {detail.user_limit ?? '—'} · <strong>grace</strong> {detail.grace_days ?? 0}d
            </p>
            <p>
              <strong>Starts</strong> {detail.starts_at ?? '—'}
              <br />
              <strong>Expires</strong> {detail.expires_at ?? '—'}
              <br />
              <strong>Updates until</strong> {detail.update_ends_at ?? '—'}
            </p>
            <p>
              <strong>Channels</strong> {(detail.allowed_channels ?? []).join(', ') || '—'}
            </p>
            <p>
              <strong>Features</strong> {(detail.features ?? []).join(', ') || 'none'}
            </p>
          </div>
        </Dialog>
      ) : null}
    </>
  )
}
