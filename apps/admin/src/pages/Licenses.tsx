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
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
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
  const [open, setOpen] = useState(false)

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

  async function onIssue(_e: FormEvent) {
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

  const productCode = (id: string) => products.find((p) => p.id === id)?.product_code ?? id.slice(0, 8)
  const customerCode = (id: string) =>
    customers.find((c) => c.id === id)?.customer_code ?? id.slice(0, 8)

  const columns: ColumnDef<License>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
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
            <option value="lifetime_usage_expiring_updates">lifetime_usage_expiring_updates</option>
            <option value="device_limited">device_limited</option>
            <option value="user_limited">user_limited</option>
          </select>
        </label>
      </CreateDialog>
    </>
  )
}
