import { Link } from 'react-router-dom'
import { CHANGELOG, PLATFORM_VERSION, RELEASE_DATE } from '../releaseInfo'

export function HelpChangelogPage() {
  return (
    <div className="guide">
      <p className="muted">
        <Link to="/help">Help</Link> / Version &amp; changelog
      </p>
      <section className="panel">
        <h2>Current version</h2>
        <div className="stat-grid" style={{ marginBottom: 0 }}>
          <div className="card stat">
            <div className="label">Platform</div>
            <div className="value">v{PLATFORM_VERSION}</div>
            <div className="hint">Released {RELEASE_DATE}</div>
          </div>
        </div>
      </section>
      {CHANGELOG.map((entry) => (
        <section key={entry.version} className="panel">
          <h2>
            v{entry.version}{' '}
            <span className="muted" style={{ fontWeight: 400, fontSize: '0.85rem' }}>
              {entry.date}
            </span>
          </h2>
          <p>{entry.summary}</p>
          <ul className="list">
            {entry.highlights.map((h) => (
              <li key={h}>
                <span>{h}</span>
              </li>
            ))}
          </ul>
        </section>
      ))}
      <p className="muted">
        Full text also lives in the repository <code>CHANGELOG.md</code>.
      </p>
    </div>
  )
}
