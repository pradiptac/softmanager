import { Link } from 'react-router-dom'

export function HelpAdminPanelPage() {
  return (
    <div className="guide">
      <p className="muted">
        <Link to="/help">Help</Link> / Advanced Panel User Guide
      </p>

      <section className="panel">
        <h2>Sign-in &amp; security</h2>
        <ul className="list">
          <li>
            <span>Email + password; privileged roles may require TOTP MFA</span>
          </li>
          <li>
            <span>
              <Link to="/forgot-password">Forgot password</Link> issues a one-time reset token
            </span>
          </li>
          <li>
            <span>
              <Link to="/account">Account</Link> → change password (revokes other sessions) or enroll
              MFA
            </span>
          </li>
        </ul>
      </section>

      <section className="panel">
        <h2>Navigation map</h2>
        <ul className="list">
          <li>
            <span>
              <Link to="/">Dashboard</Link>
            </span>
            <span className="muted">health + 24h analytics</span>
          </li>
          <li>
            <span>Licensing</span>
            <span className="muted">
              products, platforms, license plans, customers, licenses, activations
            </span>
          </li>
          <li>
            <span>Releases</span>
            <span className="muted">uploads, channels, releases, signing keys</span>
          </li>
          <li>
            <span>
              <Link to="/sdks">SDK downloads</Link>
            </span>
            <span className="muted">client archives</span>
          </li>
          <li>
            <span>
              <Link to="/audit">Audit</Link>
            </span>
            <span className="muted">trail + redacted export</span>
          </li>
        </ul>
      </section>

      <section className="panel">
        <h2>Onboard a product line</h2>
        <ol className="guide-steps">
          <li>
            <Link to="/products">Products</Link> — unique <code>product_code</code> + name
          </li>
          <li>
            <Link to="/platforms">Platforms</Link> — OS / architecture matrix per product
          </li>
          <li>
            <Link to="/plans">License plans</Link> — default model, seats, and duration templates
          </li>
          <li>
            <Link to="/customers">Customers</Link> — company records
          </li>
          <li>
            <Link to="/licenses">Licenses</Link> — issue for customer + product; copy key once
          </li>
          <li>Use row actions to suspend, resume, renew, or revoke</li>
        </ol>
      </section>

      <section className="panel">
        <h2>Administrators &amp; RBAC</h2>
        <p>
          Super admins manage operators under <Link to="/administrators">Administrators</Link>:
          create accounts (one-time temporary password), assign roles, and disable access. Role
          changes take effect on the next permission check; disabling revokes active sessions.
        </p>
      </section>

      <section className="panel">
        <h2>Manage devices</h2>
        <p>
          Open <Link to="/activations">Activations</Link>, filter by license, and deactivate seats
          that should no longer count toward the activation limit.
        </p>
      </section>

      <section className="panel">
        <h2>Ship a build</h2>
        <ol className="guide-steps">
          <li>
            <Link to="/channels">Channels</Link> — stable / beta / nightly per product
          </li>
          <li>
            <Link to="/uploads">Uploads</Link> — authorize, upload, verify checksum
          </li>
          <li>
            <Link to="/releases">Releases</Link> — draft → attach upload id → validate → publish
          </li>
          <li>Disable a release to stop serving it</li>
          <li>
            <Link to="/signing-keys">Signing keys</Link> — publish the active lease public key after
            rotating Worker secrets
          </li>
        </ol>
      </section>

      <section className="panel">
        <h2>Investigate issues</h2>
        <p>
          Use the <Link to="/">Dashboard</Link> for validation failures and download volume, then{' '}
          <Link to="/audit">Audit</Link> for who changed what. Exports never include passwords or
          secrets.
        </p>
      </section>

      <section className="panel">
        <h2>Environments</h2>
        <ul className="list">
          <li>
            <span>Production</span>
            <span className="muted">admin.iotware.store · api.iotware.store</span>
          </li>
          <li>
            <span>Staging</span>
            <span className="muted">admin-staging.iotware.store · api-staging.iotware.store</span>
          </li>
        </ul>
        <p className="muted">Never reuse production secrets or live license keys on staging.</p>
      </section>
    </div>
  )
}
