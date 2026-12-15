import { Link } from 'react-router-dom'
import { CHANGELOG, PLATFORM_VERSION, RELEASE_DATE } from '../releaseInfo'

export function HelpHomePage() {
  return (
    <div>
      <section className="panel">
        <h2>Help</h2>
        <p className="muted">
          Softmanager {PLATFORM_VERSION} · released {RELEASE_DATE}. Guides for integrators and
          panel operators.
        </p>
      </section>
      <div className="grid-2">
        <section className="panel">
          <h2>Advanced Software Integration Guide</h2>
          <p className="muted">
            Embed licensing, offline leases, and updates into Rust, Go, C#, or C++ desktop apps.
          </p>
          <div className="actions" style={{ marginTop: '0.85rem' }}>
            <Link className="btn-link" to="/help/integration">
              Open guide
            </Link>
          </div>
        </section>
        <section className="panel">
          <h2>Mobile licensing (iOS / Android)</h2>
          <p className="muted">
            License mobile apps with Swift/Kotlin clients or REST. Store updates stay on Apple /
            Google — Softmanager does not push APKs/IPAs.
          </p>
          <div className="actions" style={{ marginTop: '0.85rem' }}>
            <Link className="btn-link" to="/help/mobile">
              Open guide
            </Link>
          </div>
        </section>
        <section className="panel">
          <h2>Advanced Panel User Guide</h2>
          <p className="muted">
            Day-to-day admin workflows: products, licenses, uploads, releases, MFA, and audit.
          </p>
          <div className="actions" style={{ marginTop: '0.85rem' }}>
            <Link className="btn-link" to="/help/admin-panel">
              Open guide
            </Link>
          </div>
        </section>
        <section className="panel">
          <h2>Version &amp; changelog</h2>
          <p className="muted">Current platform release notes for operators.</p>
          <div className="actions" style={{ marginTop: '0.85rem' }}>
            <Link className="btn-link" to="/help/changelog">
              View changelog
            </Link>
          </div>
        </section>
        <section className="panel">
          <h2>SDK downloads</h2>
          <p className="muted">ZIP packages for all client SDKs and shared test vectors.</p>
          <div className="actions" style={{ marginTop: '0.85rem' }}>
            <Link className="btn-link secondary" to="/sdks">
              Go to SDKs
            </Link>
          </div>
        </section>
      </div>
      <section className="panel">
        <h2>Latest release</h2>
        <p>
          <strong>v{CHANGELOG[0]?.version}</strong> — {CHANGELOG[0]?.summary}
        </p>
      </section>
    </div>
  )
}
