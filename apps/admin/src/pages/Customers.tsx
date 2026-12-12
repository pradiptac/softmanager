import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import type { Customer } from '../types'

export function CustomersPage() {
  const [items, setItems] = useState<Customer[]>([])
  const [code, setCode] = useState('')
  const [company, setCompany] = useState('')
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const res = await apiJson<{ items: Customer[] }>('/api/v1/admin/customers')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(e: FormEvent) {
    e.preventDefault()
    setMessage('')
    const res = await apiJson('/api/v1/admin/customers', {
      method: 'POST',
      body: JSON.stringify({ customer_code: code, company_name: company }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setCode('')
    setCompany('')
    setMessage('Customer created')
    await load()
  }

  return (
    <div>
      <section className="panel">
        <h2>Create customer</h2>
        <form className="stack" onSubmit={(e) => void onCreate(e)}>
          <label>
            Customer code
            <input value={code} onChange={(e) => setCode(e.target.value)} required />
          </label>
          <label>
            Company name
            <input value={company} onChange={(e) => setCompany(e.target.value)} required />
          </label>
          <button type="submit">Create customer</button>
        </form>
        {message ? <p className="ok">{message}</p> : null}
      </section>
      <section className="panel">
        <h2>Customers</h2>
        <ul className="list">
          {items.map((c) => (
            <li key={c.id}>
              <span>
                <strong>{c.customer_code}</strong> — {c.company_name}
              </span>
              <span className="muted">{c.status}</span>
            </li>
          ))}
          {!items.length ? <li className="muted">No customers yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
