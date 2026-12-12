import { useState } from 'react'
import type { FormEvent } from 'react'
import { Link, Navigate } from 'react-router-dom'
import { useAuth } from '../auth'

export function LoginPage() {
  const { me, loading, message, login, verifyMfa, mfaSetupRequired } = useAuth()
  const [email, setEmail] = useState('admin@iotware.store')
  const [password, setPassword] = useState('')
  const [mfa, setMfa] = useState(false)
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)

  if (!loading && me && !mfaSetupRequired) return <Navigate to="/" replace />
  if (!loading && me && mfaSetupRequired) return <Navigate to="/account" replace />

  async function onLogin(e: FormEvent) {
    e.preventDefault()
    setBusy(true)
    const result = await login(email, password)
    if (result === 'mfa') setMfa(true)
    setBusy(false)
  }

  async function onMfa(e: FormEvent) {
    e.preventDefault()
    setBusy(true)
    await verifyMfa(code)
    setBusy(false)
  }

  return (
    <div className="auth-screen">
      <div className="card auth-card">
        <h1>Softmanager</h1>
        <p className="muted">Sign in to the licensing admin</p>
        {!mfa ? (
          <form className="stack" onSubmit={(e) => void onLogin(e)} style={{ marginTop: '1rem' }}>
            <label>
              Email
              <input
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                type="email"
                autoComplete="username"
                required
              />
            </label>
            <label>
              Password
              <input
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                type="password"
                autoComplete="current-password"
                required
              />
            </label>
            <button type="submit" disabled={busy}>
              Sign in
            </button>
          </form>
        ) : (
          <form className="stack" onSubmit={(e) => void onMfa(e)} style={{ marginTop: '1rem' }}>
            <p className="muted">Enter the 6-digit code from your authenticator.</p>
            <label>
              MFA code
              <input
                value={code}
                onChange={(e) => setCode(e.target.value)}
                inputMode="numeric"
                autoComplete="one-time-code"
                required
              />
            </label>
            <button type="submit" disabled={busy}>
              Verify
            </button>
          </form>
        )}
        {message ? <p className="warn">{message}</p> : null}
        {!mfa ? (
          <p className="muted" style={{ marginTop: '1rem' }}>
            <Link to="/forgot-password">Forgot password?</Link>
          </p>
        ) : null}
      </div>
    </div>
  )
}
