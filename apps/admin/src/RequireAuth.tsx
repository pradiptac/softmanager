import { Navigate, useLocation } from 'react-router-dom'
import { useAuth } from './auth'

export function RequireAuth({ children }: { children: React.ReactNode }) {
  const { me, loading, mfaSetupRequired } = useAuth()
  const location = useLocation()

  if (loading) {
    return (
      <div className="auth-screen">
        <p className="muted">Loading session…</p>
      </div>
    )
  }

  if (!me) {
    return <Navigate to="/login" replace state={{ from: location }} />
  }

  if (mfaSetupRequired && location.pathname !== '/account') {
    return <Navigate to="/account" replace />
  }

  return children
}
