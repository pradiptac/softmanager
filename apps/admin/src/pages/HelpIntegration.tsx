import { Link } from 'react-router-dom'

export function HelpIntegrationPage() {
  return (
    <div className="guide">
      <p className="muted">
        <Link to="/help">Help</Link> / Advanced Software Integration Guide
      </p>
      <section className="panel">
        <h2>1. Choose an SDK</h2>
        <p className="muted">
          Softmanager ships Rust, Go, C#, and C++ clients that speak the same versioned REST API and
          verify Ed25519 leases offline.
        </p>
        <ul className="list">
          <li>
            <span>
              Rust — ZIP includes <code>rust-sdk</code> plus sibling crates (or{' '}
              <code>git = &quot;https://github.com/pradiptac/softmanager.git&quot;</code>)
            </span>
            <Link to="/sdks">Download</Link>
          </li>
          <li>
            <span>Go — <code>sdks/go</code></span>
            <Link to="/sdks">Download</Link>
          </li>
          <li>
            <span>C# / .NET 8 — <code>sdks/csharp</code></span>
            <Link to="/sdks">Download</Link>
          </li>
          <li>
            <span>C++17 — <code>sdks/cpp</code></span>
            <Link to="/sdks">Download</Link>
          </li>
          <li>
            <span>
              Swift / Kotlin — licensing only for iOS &amp; Android (
              <Link to="/help/mobile">mobile guide</Link>)
            </span>
            <Link to="/sdks">Download</Link>
          </li>
        </ul>
        <p className="muted">
          API bases: production <code>https://api.iotware.store</code> · staging{' '}
          <code>https://api-staging.iotware.store</code>
        </p>
      </section>

      <section className="panel">
        <h2>2. Product identity</h2>
        <p>
          Create the product in <Link to="/products">Products</Link> and treat{' '}
          <code>product_code</code> as immutable. Every activate, validate, and update call must
          send that code.
        </p>
      </section>

      <section className="panel">
        <h2>3. Online license lifecycle</h2>
        <ol className="guide-steps">
          <li>
            Create the customer with a registered email under{' '}
            <Link to="/customers">Customers</Link>, then issue a license under{' '}
            <Link to="/licenses">Licenses</Link>. Copy the plaintext key once.
          </li>
          <li>
            App calls activate with license key + registered email + a stable device id (survives
            app upgrades).
          </li>
          <li>
            Periodically validate (launch and/or timer using <code>next_validation_after</code>);
            deactivate when reclaiming a seat.
          </li>
        </ol>
        <p className="muted">Seat limits and suspend/revoke are enforced on the server.</p>
      </section>

      <section className="panel">
        <h2>4. Offline leases</h2>
        <p>
          Activation/validation returns a signed lease. SDKs verify the Ed25519 signature against
          keys from <code>GET /api/v1/keys/lease</code>, then check device/product binding and time
          windows. Never ship private signing seeds with the client.
        </p>
      </section>

      <section className="panel">
        <h2>5. Updates</h2>
        <ol className="guide-steps">
          <li>
            Check for updates manually or on a timer with activation, version, platform,
            architecture, and channel.
          </li>
          <li>
            Authorize download; the app GETs a short-lived <strong>presigned R2</strong> URL
            directly (not through the Worker).
          </li>
          <li>Verify SHA-256 before apply; fall back to full installer if a patch fails.</li>
        </ol>
      </section>

      <section className="panel">
        <h2>6. Entitlements</h2>
        <p>
          Usage rights and update rights are separate. Read features, channels, and{' '}
          <code>updates_until</code> from lease claims instead of hard-coding SKUs in the app.
        </p>
      </section>

      <section className="panel">
        <h2>7. Conformance &amp; checklist</h2>
        <p>
          Exercise <Link to="/sdks">shared test vectors</Link> so all language SDKs agree on
          canonical JSON and lease verification.
        </p>
        <ul className="list">
          <li>
            <span>Staging smoke against api-staging</span>
            <span className="muted">required</span>
          </li>
          <li>
            <span>Stable device id across upgrades</span>
            <span className="muted">required</span>
          </li>
          <li>
            <span>Offline lease verify after first online session</span>
            <span className="muted">required</span>
          </li>
          <li>
            <span>Update hash verify + full-installer fallback</span>
            <span className="muted">required</span>
          </li>
        </ul>
      </section>
    </div>
  )
}
