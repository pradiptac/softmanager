import { useEffect, useState } from 'react'
import './App.css'

type Health = {
  status: string
  service: string
  phase: string
}

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? 'http://127.0.0.1:8787'

export default function App() {
  const [health, setHealth] = useState<Health | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    fetch(`${API_BASE}/health`)
      .then(async (res) => {
        if (!res.ok) throw new Error(`HTTP ${res.status}`)
        return res.json() as Promise<Health>
      })
      .then((data) => {
        if (!cancelled) setHealth(data)
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : 'API unreachable')
        }
      })
    return () => {
      cancelled = true
    }
  }, [])

  return (
    <div className="shell">
      <header className="top">
        <p className="brand">Softmanager</p>
        <p className="env">Admin · foundation</p>
      </header>

      <main className="hero">
        <h1>Control plane for company licenses and updates</h1>
        <p className="lede">
          Phase 1 scaffold. Product, customer, and license screens arrive in
          later phases. This shell only proves the admin app builds and can
          reach the API Worker.
        </p>

        <div className="status" aria-live="polite">
          <span className="label">API</span>
          <code>{API_BASE}</code>
          {health ? (
            <span className="ok">
              {health.service} · phase {health.phase} · {health.status}
            </span>
          ) : error ? (
            <span className="warn">offline ({error})</span>
          ) : (
            <span className="muted">checking…</span>
          )}
        </div>
      </main>
    </div>
  )
}
