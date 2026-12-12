import { useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'

export function AccountPage() {
  const {
    me,
    message,
    mfaSetupRequired,
    mfaSecret,
    mfaOtpauth,
    startMfaSetup,
    confirmMfa,
    logout,
    refresh,
    setMessage,
  } = useAuth()
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)
  const [currentPassword, setCurrentPassword] = useState('')
  const [newPassword, setNewPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  const [passwordError, setPasswordError] = useState('')
  const [passwordOk, setPasswordOk] = useState('')

  async function onConfirm(e: FormEvent) {
    e.preventDefault()
    setBusy(true)
    await confirmMfa(code)
    setCode('')
    setBusy(false)
  }

  async function onChangePassword(e: FormEvent) {
    e.preventDefault()
    setPasswordError('')
    setPasswordOk('')
    if (newPassword.length < 12) {
      setPasswordError('Password must be at least 12 characters.')
      return
    }
    if (newPassword !== confirmPassword) {
      setPasswordError('New passwords do not match.')
      return
    }
    setBusy(true)
    const res = await apiJson('/api/v1/admin/auth/password/change', {
      method: 'POST',
      body: JSON.stringify({
        current_password: currentPassword,
        new_password: newPassword,
      }),
    })
    setBusy(false)
    if (!res.ok) {
      setPasswordError(errMessage(res.data, res.status))
      return
    }
    setCurrentPassword('')
    setNewPassword('')
    setConfirmPassword('')
    setPasswordOk('Password updated. Other sessions were signed out.')
    setMessage('Password updated')
    await refresh()
  }

  return (
    <div>
      <section className="panel">
        <h2>Session</h2>
        <p>
          <strong>{me?.admin_user_id}</strong>
        </p>
        <p className="muted">
          Roles: {me?.roles?.join(', ') || '—'} ·{' '}
          {me?.can_write_licenses ? 'can write licenses' : 'read-only licenses'} · MFA{' '}
          {me?.mfa_enabled ? 'enabled' : 'not enabled'}
        </p>
        <button type="button" className="secondary" onClick={() => void logout()}>
          Sign out
        </button>
      </section>

      <section className="panel">
        <h2>Change password</h2>
        <p className="muted">Requires your current password. Minimum 12 characters.</p>
        <form className="stack" onSubmit={(e) => void onChangePassword(e)}>
          <label>
            Current password
            <input
              type="password"
              value={currentPassword}
              onChange={(e) => setCurrentPassword(e.target.value)}
              autoComplete="current-password"
              required
            />
          </label>
          <label>
            New password
            <input
              type="password"
              value={newPassword}
              onChange={(e) => setNewPassword(e.target.value)}
              autoComplete="new-password"
              required
              minLength={12}
            />
          </label>
          <label>
            Confirm new password
            <input
              type="password"
              value={confirmPassword}
              onChange={(e) => setConfirmPassword(e.target.value)}
              autoComplete="new-password"
              required
              minLength={12}
            />
          </label>
          <button type="submit" disabled={busy}>
            Update password
          </button>
        </form>
        {passwordOk ? <p className="ok">{passwordOk}</p> : null}
        {passwordError ? <p className="warn">{passwordError}</p> : null}
      </section>

      <section className="panel">
        <h2>MFA enrollment</h2>
        {(mfaSetupRequired || !me?.mfa_enabled) && (
          <p className="muted">
            Privileged administrators should enable TOTP before using write APIs when MFA is
            required.
          </p>
        )}
        {!mfaSecret ? (
          <button type="button" onClick={() => void startMfaSetup()}>
            Generate authenticator secret
          </button>
        ) : (
          <>
            <p className="ok">
              Secret: <code>{mfaSecret}</code>
            </p>
            {mfaOtpauth ? (
              <p className="muted" style={{ wordBreak: 'break-all' }}>
                {mfaOtpauth}
              </p>
            ) : null}
            <form className="stack" onSubmit={(e) => void onConfirm(e)}>
              <label>
                Code from authenticator
                <input
                  value={code}
                  onChange={(e) => setCode(e.target.value)}
                  inputMode="numeric"
                  autoComplete="one-time-code"
                  required
                />
              </label>
              <button type="submit" disabled={busy}>
                Confirm MFA
              </button>
            </form>
          </>
        )}
        {message ? <p className="ok">{message}</p> : null}
      </section>
    </div>
  )
}
