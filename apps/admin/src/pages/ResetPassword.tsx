import { useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { apiJson, errMessage } from '../api'

export function ResetPasswordPage() {
  const [params] = useSearchParams()
  const navigate = useNavigate()
  const initialToken = useMemo(() => params.get('token') ?? '', [params])
  const [token, setToken] = useState(initialToken)
  const [password, setPassword] = useState('')
  const [confirm, setConfirm] = useState('')
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState('')
  const [warn, setWarn] = useState('')

  async function onSubmit(e: FormEvent) {
    e.preventDefault()
    setWarn('')
    setMessage('')
    if (password.length < 12) {
      setWarn('Password must be at least 12 characters.')
      return
    }
    if (password !== confirm) {
      setWarn('Passwords do not match.')
      return
    }
    setBusy(true)
    const res = await apiJson('/api/v1/admin/auth/password/reset', {
      method: 'POST',
      body: JSON.stringify({ token: token.trim(), new_password: password }),
    })
    setBusy(false)
    if (!res.ok) {
      setWarn(errMessage(res.data, res.status))
      return
    }
    setMessage('Password updated. Sign in with your new password.')
    setTimeout(() => navigate('/login', { replace: true }), 800)
  }

  return (
    <div className="auth-screen">
      <div className="card auth-card">
        <h1>Reset password</h1>
        <p className="muted">Choose a new password (at least 12 characters).</p>
        <form className="stack" onSubmit={(e) => void onSubmit(e)} style={{ marginTop: '1rem' }}>
          {!initialToken ? (
            <label>
              Reset token
              <input
                value={token}
                onChange={(e) => setToken(e.target.value)}
                autoComplete="off"
                required
              />
            </label>
          ) : null}
          <label>
            New password
            <input
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              type="password"
              autoComplete="new-password"
              required
              minLength={12}
            />
          </label>
          <label>
            Confirm password
            <input
              value={confirm}
              onChange={(e) => setConfirm(e.target.value)}
              type="password"
              autoComplete="new-password"
              required
              minLength={12}
            />
          </label>
          <button type="submit" disabled={busy || !token.trim()}>
            Update password
          </button>
        </form>
        {message ? <p className="ok">{message}</p> : null}
        {warn ? <p className="warn">{warn}</p> : null}
        <p className="muted" style={{ marginTop: '1rem' }}>
          <Link to="/login">Back to sign in</Link>
        </p>
      </div>
    </div>
  )
}
