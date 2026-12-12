import { useState } from 'react'
import type { FormEvent } from 'react'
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
  } = useAuth()
  const [code, setCode] = useState('')
  const [busy, setBusy] = useState(false)

  async function onConfirm(e: FormEvent) {
    e.preventDefault()
    setBusy(true)
    await confirmMfa(code)
    setCode('')
    setBusy(false)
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
