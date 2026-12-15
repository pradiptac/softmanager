import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import {
  Badge,
  CreateDialog,
  Linkish,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { Customer } from '../types'

export function CustomersPage() {
  const [items, setItems] = useState<Customer[]>([])
  const [code, setCode] = useState('')
  const [company, setCompany] = useState('')
  const [email, setEmail] = useState('')
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    const res = await apiJson<{ items: Customer[] }>('/api/v1/admin/customers')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    setMessage('')
    const res = await apiJson('/api/v1/admin/customers', {
      method: 'POST',
      body: JSON.stringify({
        customer_code: code,
        company_name: company,
        email: email.trim(),
      }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setCode('')
    setCompany('')
    setEmail('')
    setOpen(false)
    setMessage('Customer created')
    await load()
  }

  const columns: ColumnDef<Customer>[] = [
    {
      id: 'id',
      header: 'id',
      primary: true,
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'customer_code',
      header: 'code',
      primary: true,
      cell: (r) => r.customer_code,
      value: (r) => r.customer_code,
    },
    {
      id: 'company_name',
      header: 'name',
      primary: true,
      cell: (r) => r.company_name,
      value: (r) => r.company_name,
    },
    {
      id: 'email',
      header: 'email',
      primary: true,
      cell: (r) => r.email ?? '—',
      value: (r) => r.email ?? '',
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

  const filters: FilterDef<Customer>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(items.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
  ]

  return (
    <>
      <ResourceTable
        resourceKey="customers"
        crumbs={['Licensing', 'Customers']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search customers..."
        message={message}
        primaryAction={{ label: 'New customer', onClick: () => setOpen(true) }}
      />
      <CreateDialog
        title="New customer"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create customer"
      >
        <label>
          Customer code
          <input value={code} onChange={(e) => setCode(e.target.value)} required />
        </label>
        <label>
          Company name
          <input value={company} onChange={(e) => setCompany(e.target.value)} required />
        </label>
        <label>
          Registered email
          <input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
            autoComplete="email"
          />
        </label>
      </CreateDialog>
    </>
  )
}
