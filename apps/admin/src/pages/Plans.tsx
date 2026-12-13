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
import type { LicensePlan, Product } from '../types'

const LICENSE_MODELS = [
  'perpetual',
  'subscription',
  'trial',
  'lifetime_usage_expiring_updates',
  'device_limited',
  'user_limited',
  'concurrent',
]

export function PlansPage() {
  const { me } = useAuth()
  const [items, setItems] = useState<LicensePlan[]>([])
  const [products, setProducts] = useState<Product[]>([])
  const [productId, setProductId] = useState('')
  const [name, setName] = useState('')
  const [licenseModel, setLicenseModel] = useState('subscription')
  const [activationLimit, setActivationLimit] = useState('1')
  const [userLimit, setUserLimit] = useState('')
  const [durationDays, setDurationDays] = useState('365')
  const [graceDays, setGraceDays] = useState('0')
  const [updatesDays, setUpdatesDays] = useState('365')
  const [channels, setChannels] = useState('stable')
  const [features, setFeatures] = useState('')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const [plans, prods] = await Promise.all([
      apiJson<{ items: LicensePlan[] }>('/api/v1/admin/license-plans'),
      apiJson<{ items: Product[] }>('/api/v1/admin/products'),
    ])
    if (plans.ok) setItems(plans.data?.items ?? [])
    if (prods.ok) {
      const list = prods.data?.items ?? []
      setProducts(list)
      setProductId((cur) => cur || list[0]?.id || '')
    }
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    setMessage('')
    const body: Record<string, unknown> = {
      product_id: productId,
      name,
      license_model: licenseModel,
    }
    const act = Number(activationLimit)
    if (activationLimit.trim() && Number.isFinite(act)) body.default_activation_limit = act
    const users = Number(userLimit)
    if (userLimit.trim() && Number.isFinite(users)) body.default_user_limit = users
    const days = Number(durationDays)
    if (durationDays.trim() && Number.isFinite(days)) body.default_duration_days = days
    const grace = Number(graceDays)
    if (graceDays.trim() && Number.isFinite(grace)) body.grace_days = grace
    const upd = Number(updatesDays)
    if (updatesDays.trim() && Number.isFinite(upd)) body.updates_days = upd
    const ch = channels
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
    if (ch.length) body.allowed_channels = ch
    const feats = features
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
      .map((code) => ({ code, value: true }))
    if (feats.length) body.features = feats

    const res = await apiJson('/api/v1/admin/license-plans', {
      method: 'POST',
      body: JSON.stringify(body),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setName('')
    setOpen(false)
    setMessage('License plan created')
    await load()
  }

  const productCode = (id: string) =>
    products.find((p) => p.id === id)?.product_code ?? id.slice(0, 8)

  const columns: ColumnDef<LicensePlan>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'name',
      header: 'name',
      primary: true,
      cell: (r) => r.name,
      value: (r) => r.name,
    },
    {
      id: 'product',
      header: 'product',
      cell: (r) => productCode(r.product_id),
      value: (r) => productCode(r.product_id),
    },
    {
      id: 'model',
      header: 'model',
      cell: (r) => <Badge>{r.license_model}</Badge>,
      value: (r) => r.license_model,
    },
    {
      id: 'activations',
      header: 'activations',
      align: 'right',
      cell: (r) => <Muted>{r.default_activation_limit ?? '—'}</Muted>,
      value: (r) => r.default_activation_limit ?? 0,
    },
    {
      id: 'users',
      header: 'users',
      align: 'right',
      cell: (r) => <Muted>{r.default_user_limit ?? '—'}</Muted>,
      value: (r) => r.default_user_limit ?? 0,
    },
    {
      id: 'days',
      header: 'days',
      align: 'right',
      cell: (r) => <Muted>{r.default_duration_days ?? '—'}</Muted>,
      value: (r) => r.default_duration_days ?? 0,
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
  ]

  const filters: FilterDef<LicensePlan>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(items.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
    {
      id: 'model',
      label: 'Model',
      options: [...new Set(items.map((i) => i.license_model))].map((s) => ({
        value: s,
        label: s,
      })),
      getValue: (r) => r.license_model,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="license-plans"
        crumbs={['Licensing', 'License plans']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search plans..."
        message={message}
        primaryAction={{
          label: 'New plan',
          onClick: () => setOpen(true),
          disabled: !me?.can_write_licenses,
        }}
        rowActions={(r) => (
          <div className="row-actions">
            <button
              type="button"
              disabled={!me?.can_write_licenses}
              onClick={async () => {
                const res = await apiJson(`/api/v1/admin/license-plans/${r.id}`, {
                  method: 'POST',
                  body: JSON.stringify({
                    status: r.status === 'archived' ? 'active' : 'archived',
                  }),
                })
                setMessage(res.ok ? 'Plan updated' : errMessage(res.data, res.status))
                await load()
              }}
            >
              {r.status === 'archived' ? 'Unarchive' : 'Archive'}
            </button>
          </div>
        )}
      />
      <CreateDialog
        title="New license plan"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create plan"
      >
        <label>
          Product
          <select value={productId} onChange={(e) => setProductId(e.target.value)} required>
            {products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.product_code} — {p.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Name
          <input value={name} onChange={(e) => setName(e.target.value)} required />
        </label>
        <label>
          License model
          <select value={licenseModel} onChange={(e) => setLicenseModel(e.target.value)}>
            {LICENSE_MODELS.map((m) => (
              <option key={m} value={m}>
                {m}
              </option>
            ))}
          </select>
        </label>
        <label>
          Default activation limit
          <input
            type="number"
            min={0}
            value={activationLimit}
            onChange={(e) => setActivationLimit(e.target.value)}
          />
        </label>
        <label>
          Default user limit
          <input
            type="number"
            min={0}
            value={userLimit}
            onChange={(e) => setUserLimit(e.target.value)}
            placeholder="optional"
          />
        </label>
        <label>
          Default duration (days)
          <input
            type="number"
            min={0}
            value={durationDays}
            onChange={(e) => setDurationDays(e.target.value)}
            placeholder="optional"
          />
        </label>
        <label>
          Grace days
          <input
            type="number"
            min={0}
            value={graceDays}
            onChange={(e) => setGraceDays(e.target.value)}
          />
        </label>
        <label>
          Update window (days)
          <input
            type="number"
            min={0}
            value={updatesDays}
            onChange={(e) => setUpdatesDays(e.target.value)}
          />
        </label>
        <label>
          Default channels
          <input
            value={channels}
            onChange={(e) => setChannels(e.target.value)}
            placeholder="stable,beta"
          />
        </label>
        <label>
          Feature codes
          <input
            value={features}
            onChange={(e) => setFeatures(e.target.value)}
            placeholder="feature.remote_access"
          />
        </label>
      </CreateDialog>
    </>
  )
}
