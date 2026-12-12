import { Badge, StatusCheck, statusTone } from '../components/table'
import { API_BASE } from '../types'
import {
  KvTable,
  MetricCard,
  SuggestionList,
  SystemShell,
  useSystemStatus,
} from './systemShared'

export function SystemServerPage() {
  const { data, error, loading, latencyMs, reload } = useSystemStatus()
  const s = data?.server

  return (
    <SystemShell
      title="Server"
      subtitle="Worker health, bindings, security posture, and performance hints."
      loading={loading}
      error={error}
      onRefresh={() => void reload()}
    >
      {s ? (
        <>
          <div className="stat-grid">
            <MetricCard
              label="Health"
              value={<Badge tone={statusTone(s.status)}>{s.status}</Badge>}
              hint={s.service}
            />
            <MetricCard label="Version" value={`v${s.version}`} hint={`phase ${s.phase}`} />
            <MetricCard
              label="Latency"
              value={latencyMs != null ? `${latencyMs} ms` : '—'}
              hint="Round-trip to /system/status"
            />
            <MetricCard label="Runtime" value={s.runtime} hint={s.region_hint} />
          </div>

          <div className="grid-2">
            <section className="panel">
              <h2>Details</h2>
              <KvTable
                rows={[
                  { key: 'API base', value: API_BASE },
                  { key: 'Worker', value: s.worker_name },
                  { key: 'Service', value: s.service },
                  { key: 'Checked at', value: new Date(s.checked_at_ms).toLocaleString() },
                  {
                    key: 'D1 binding',
                    value: <StatusCheck active={s.d1_bound} />,
                  },
                  {
                    key: 'R2 ARTIFACTS',
                    value: <StatusCheck active={s.r2_bound} />,
                  },
                  {
                    key: 'Require admin MFA',
                    value: <StatusCheck active={s.require_admin_mfa} />,
                  },
                  {
                    key: 'Reset token in API',
                    value: s.password_reset_return_token ? (
                      <Badge tone="warn">enabled</Badge>
                    ) : (
                      <Badge tone="good">off</Badge>
                    ),
                  },
                ]}
              />
            </section>
            <section className="panel">
              <h2>Suggestions</h2>
              <SuggestionList items={s.suggestions} />
            </section>
          </div>
        </>
      ) : null}
    </SystemShell>
  )
}
