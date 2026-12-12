import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import type { Product } from '../types'

export function ProductsPage() {
  const [items, setItems] = useState<Product[]>([])
  const [code, setCode] = useState('')
  const [name, setName] = useState('')
  const [message, setMessage] = useState('')

  const load = useCallback(async () => {
    const res = await apiJson<{ items: Product[] }>('/api/v1/admin/products')
    if (res.ok) setItems(res.data?.items ?? [])
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(e: FormEvent) {
    e.preventDefault()
    setMessage('')
    const res = await apiJson('/api/v1/admin/products', {
      method: 'POST',
      body: JSON.stringify({ product_code: code, name }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setCode('')
    setName('')
    setMessage('Product created')
    await load()
  }

  return (
    <div>
      <section className="panel">
        <h2>Create product</h2>
        <form className="stack" onSubmit={(e) => void onCreate(e)}>
          <label>
            Product code
            <input value={code} onChange={(e) => setCode(e.target.value)} required />
          </label>
          <label>
            Name
            <input value={name} onChange={(e) => setName(e.target.value)} required />
          </label>
          <button type="submit">Create product</button>
        </form>
        {message ? <p className={message.includes('failed') || message.startsWith('HTTP') ? 'warn' : 'ok'}>{message}</p> : null}
      </section>
      <section className="panel">
        <h2>Catalog</h2>
        <ul className="list">
          {items.map((p) => (
            <li key={p.id}>
              <span>
                <strong>{p.product_code}</strong> — {p.name}
              </span>
              <span className="muted">{p.status}</span>
            </li>
          ))}
          {!items.length ? <li className="muted">No products yet</li> : null}
        </ul>
      </section>
    </div>
  )
}
