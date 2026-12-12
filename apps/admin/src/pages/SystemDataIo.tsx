import { Link } from 'react-router-dom'
import {
  MetricCard,
  SuggestionList,
  SystemShell,
  useSystemStatus,
} from './systemShared'

export function SystemDataIoPage() {
  const { data, error, loading, reload } = useSystemStatus()
  const io = data?.io

  const inputTotal = (io?.uploads_completed ?? 0) + (io?.activation_attempts ?? 0)
  const outputTotal =
    (io?.validations_ok ?? 0) +
    (io?.validations_failed ?? 0) +
    (io?.download_authorizations ?? 0) +
    (io?.update_results ?? 0)

  return (
    <SystemShell
      title="Data I/O"
      subtitle="Inbound and outbound control-plane traffic for the last 24 hours."
      loading={loading}
      error={error}
      onRefresh={() => void reload()}
    >
      {io ? (
        <>
          <div className="stat-grid">
            <MetricCard label="Window" value={io.window} hint="rolling" />
            <MetricCard label="Input events" value={inputTotal} hint="uploads + activation attempts" />
            <MetricCard label="Output events" value={outputTotal} hint="validations + downloads + updates" />
            <MetricCard label="License events" value={io.license_events} />
            <MetricCard label="Audit events" value={io.audit_events} hint={<Link to="/audit">Audit log</Link>} />
          </div>

          <div className="grid-2">
            <section className="panel">
              <h2>Input</h2>
              <ul className="list">
                <li>
                  <span>Uploads completed</span>
                  <strong>{io.uploads_completed}</strong>
                </li>
                <li>
                  <span>Activation attempts</span>
                  <strong>{io.activation_attempts}</strong>
                </li>
              </ul>
              <p className="muted" style={{ marginTop: '0.75rem' }}>
                Clients and admins pushing artifacts or device activations into the control plane.
              </p>
            </section>
            <section className="panel">
              <h2>Output</h2>
              <ul className="list">
                <li>
                  <span>Validations ok</span>
                  <strong>{io.validations_ok}</strong>
                </li>
                <li>
                  <span>Validations failed</span>
                  <strong style={{ color: 'var(--critical)' }}>{io.validations_failed}</strong>
                </li>
                <li>
                  <span>Download authorizations</span>
                  <strong>{io.download_authorizations}</strong>
                </li>
                <li>
                  <span>Update results</span>
                  <strong>{io.update_results}</strong>
                </li>
              </ul>
            </section>
          </div>

          <div className="grid-2">
            <section className="panel">
              <h2>Notes</h2>
              <ul className="list">
                {io.notes.map((n) => (
                  <li key={n} className="muted">
                    {n}
                  </li>
                ))}
              </ul>
            </section>
            <section className="panel">
              <h2>Suggestions</h2>
              <SuggestionList items={io.suggestions} />
            </section>
          </div>
        </>
      ) : null}
    </SystemShell>
  )
}
