import { useState } from 'react'
import type { FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { apiJson, errMessage } from '../api'

type ForgotResponse = {
  status?: string
  message?: string
  reset_token?: string
}

export function ForgotPasswordPage() {
  const navigate = useNavigate()
  const [email, setEmail] = useState('admin@iotware.store')
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState('')
  const [warn, setWarn] = useState('')
  const [resetToken, setResetToken] = useState<string | null>(null)

  async function onSubmit(e: FormEvent) {
    e.preventDefault()
    setBusy(true)
    setWarn('')
    setMessage('')
    setResetToken(null)
    const res = await apiJson<ForgotResponse>('/api/v1/admin/auth/password/forgot', {
      method: 'POST',
      body: JSON.stringify({ email }),
    })
    setBusy(false)
    if (!res.ok) {
      setWarn(errMessage(res.data, res.status))
      return
    }
    setMessage(res.data?.message ?? 'If an account exists, a reset was prepared.')
    if (res.data?.reset_token) {
      setResetToken(res.data.reset_token)
    }
  }

  return (
    <div className="auth-screen">
      <div className="card auth-card">
        <h1>Forgot password</h1>
        <p className="muted">Enter your admin email to start a password reset.</p>
        <form className="stack" onSubmit={(e) => void onSubmit(e)} style={{ marginTop: '1rem' }}>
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
          <button type="submit" disabled={busy}>
            Request reset
          </button>
        </form>
        {message ? <p className="ok">{message}</p> : null}
        {warn ? <p className="warn">{warn}</p> : null}
        {resetToken ? (
          <div className="stack" style={{ marginTop: '0.75rem' }}>
            <p className="muted">
              One-time reset token (local/dev only — staging and production deliver resets
              out-of-band):
            </p>
            <button
              type="button"
              onClick={() =>
                void navigate(`/reset-password?token=${encodeURIComponent(resetToken)}`)
              }
            >
              Continue to set a new password
            </button>
          </div>
        ) : message ? (
          <p className="muted" style={{ marginTop: '0.75rem' }}>
            Check your email for a reset link when mail delivery is configured (Resend or webhook).
            If nothing arrives, ask an operator to confirm <code>RESEND_API_KEY</code> / webhook
            secrets, or use the bootstrap break-glass script.
          </p>
        ) : null}
        <p className="muted" style={{ marginTop: '1rem' }}>
          <Link to="/login">Back to sign in</Link>
        </p>
      </div>
    </div>
  )
}
