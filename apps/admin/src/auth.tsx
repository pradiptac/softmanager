import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react'
import { apiJson, errMessage } from './api'
import type { Me } from './types'

type LoginResult = 'ok' | 'mfa' | 'mfa_setup' | 'error'

type AuthState = {
  me: Me | null
  loading: boolean
  message: string
  mfaSetupRequired: boolean
  mfaSecret: string | null
  mfaOtpauth: string | null
  refresh: () => Promise<void>
  login: (email: string, password: string) => Promise<LoginResult>
  verifyMfa: (code: string) => Promise<boolean>
  startMfaSetup: () => Promise<boolean>
  confirmMfa: (code: string) => Promise<boolean>
  logout: () => Promise<void>
  setMessage: (m: string) => void
  setMfaSetupRequired: (v: boolean) => void
}

const AuthContext = createContext<AuthState | null>(null)

export function AuthProvider({ children }: { children: ReactNode }) {
  const [me, setMe] = useState<Me | null>(null)
  const [loading, setLoading] = useState(true)
  const [message, setMessage] = useState('')
  const [mfaSetupRequired, setMfaSetupRequired] = useState(false)
  const [mfaSecret, setMfaSecret] = useState<string | null>(null)
  const [mfaOtpauth, setMfaOtpauth] = useState<string | null>(null)
  const [mfaToken, setMfaToken] = useState<string | null>(null)

  const refresh = useCallback(async () => {
    const res = await apiJson<Me>('/api/v1/admin/auth/me')
    setMe(res.ok ? res.data : null)
    setLoading(false)
  }, [])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const login = useCallback(
    async (email: string, password: string): Promise<LoginResult> => {
      setMessage('')
      setMfaToken(null)
      const res = await apiJson<{
        mfa_required?: boolean
        mfa_setup_required?: boolean
        mfa_token?: string
      }>('/api/v1/admin/auth/login', {
        method: 'POST',
        body: JSON.stringify({ email, password }),
      })
      if (!res.ok) {
        setMessage(errMessage(res.data, res.status))
        return 'error'
      }
      if (res.data?.mfa_required) {
        setMfaToken(res.data.mfa_token ?? null)
        return 'mfa'
      }
      if (res.data?.mfa_setup_required) {
        setMfaSetupRequired(true)
        await refresh()
        return 'mfa_setup'
      }
      await refresh()
      return 'ok'
    },
    [refresh],
  )

  const verifyMfa = useCallback(
    async (code: string) => {
      setMessage('')
      const res = await apiJson('/api/v1/admin/auth/mfa/verify', {
        method: 'POST',
        body: JSON.stringify({
          code,
          ...(mfaToken ? { mfa_token: mfaToken } : {}),
        }),
      })
      if (!res.ok) {
        setMessage(errMessage(res.data, res.status))
        return false
      }
      setMfaToken(null)
      await refresh()
      return true
    },
    [refresh, mfaToken],
  )

  const startMfaSetup = useCallback(async () => {
    setMessage('')
    const res = await apiJson<{ secret?: string; otpauth_url?: string }>(
      '/api/v1/admin/auth/mfa/setup',
      { method: 'POST' },
    )
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return false
    }
    setMfaSecret(res.data?.secret ?? null)
    setMfaOtpauth(res.data?.otpauth_url ?? null)
    setMfaSetupRequired(true)
    return true
  }, [])

  const confirmMfa = useCallback(
    async (code: string) => {
      setMessage('')
      const res = await apiJson('/api/v1/admin/auth/mfa/confirm', {
        method: 'POST',
        body: JSON.stringify({ code }),
      })
      if (!res.ok) {
        setMessage(errMessage(res.data, res.status))
        return false
      }
      setMfaSetupRequired(false)
      setMfaSecret(null)
      setMfaOtpauth(null)
      setMessage('MFA enrolled')
      await refresh()
      return true
    },
    [refresh],
  )

  const logout = useCallback(async () => {
    await apiJson('/api/v1/admin/auth/logout', { method: 'POST' })
    setMe(null)
    setMfaSetupRequired(false)
    setMfaSecret(null)
    setMfaOtpauth(null)
    setMfaToken(null)
  }, [])

  const value = useMemo(
    () => ({
      me,
      loading,
      message,
      mfaSetupRequired,
      mfaSecret,
      mfaOtpauth,
      refresh,
      login,
      verifyMfa,
      startMfaSetup,
      confirmMfa,
      logout,
      setMessage,
      setMfaSetupRequired,
    }),
    [
      me,
      loading,
      message,
      mfaSetupRequired,
      mfaSecret,
      mfaOtpauth,
      refresh,
      login,
      verifyMfa,
      startMfaSetup,
      confirmMfa,
      logout,
    ],
  )

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>
}

export function useAuth() {
  const ctx = useContext(AuthContext)
  if (!ctx) throw new Error('useAuth outside provider')
  return ctx
}
