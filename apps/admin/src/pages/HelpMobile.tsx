import { Link } from 'react-router-dom'

export function HelpMobilePage() {
  return (
    <div className="guide">
      <p className="muted">
        <Link to="/help">Help</Link> / Mobile licensing (iOS / Android)
      </p>
      <section className="panel">
        <h2>What Softmanager does on mobile</h2>
        <p>
          Softmanager <strong>licenses and entitles</strong> iOS and Android apps (activate, validate,
          offline leases). It does <strong>not</strong> push App Store or Play Store updates — keep
          shipping binaries through Apple / Google (or your MDM).
        </p>
      </section>

      <section className="panel">
        <h2>Operator checklist</h2>
        <ol className="guide-steps">
          <li>
            Create the product under <Link to="/products">Products</Link> (immutable{' '}
            <code>product_code</code>).
          </li>
          <li>
            Add <code>ios</code> / <code>android</code> rows under{' '}
            <Link to="/platforms">Platforms</Link> (architecture such as <code>aarch64</code>).
          </li>
          <li>
            Define a <Link to="/plans">license plan</Link>, create the{' '}
            <Link to="/customers">customer</Link> with email, then{' '}
            <Link to="/licenses">issue a license</Link> (copy the key once).
          </li>
        </ol>
      </section>

      <section className="panel">
        <h2>App integration</h2>
        <p className="muted">
          Same REST API as desktop. Prefer the Swift or Kotlin thin clients (licensing only).
        </p>
        <ul className="list">
          <li>
            <span>
              Activate — <code>POST /api/v1/licenses/activate</code> with key, email, stable{' '}
              <code>device_id</code>, <code>os</code> = <code>ios</code> / <code>android</code>
            </span>
          </li>
          <li>
            <span>
              Validate — <code>POST /api/v1/licenses/validate</code>; verify leases with{' '}
              <code>GET /api/v1/keys/lease</code>
            </span>
          </li>
          <li>
            <span>
              SDKs — Swift (<code>sdks/swift</code>) and Kotlin (<code>sdks/kotlin</code>)
            </span>
            <Link to="/sdks">Download</Link>
          </li>
        </ul>
        <p className="muted">
          API bases: <code>https://api.iotware.store</code> ·{' '}
          <code>https://api-staging.iotware.store</code>
        </p>
      </section>

      <section className="panel">
        <h2>LANDROP</h2>
        <p>
          Production product <code>LANDROP</code> includes supported platforms for Windows plus{' '}
          <code>ios/aarch64</code> and <code>android</code> (<code>aarch64</code>, <code>armv7</code>
          ). Issue licenses from the admin panel; mobile apps should use the Swift/Kotlin clients or
          REST — not Softmanager update download APIs.
        </p>
      </section>
    </div>
  )
}
