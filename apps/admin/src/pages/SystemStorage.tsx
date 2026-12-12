import { Link } from 'react-router-dom'
import { Badge, ResourceTable, statusTone, type ColumnDef } from '../components/table'
import type { SystemCountRow } from '../types'
import {
  fmtBytes,
  MetricCard,
  SuggestionList,
  SystemShell,
  useSystemStatus,
} from './systemShared'

export function SystemStoragePage() {
  const { data, error, loading, reload } = useSystemStatus()
  const s = data?.storage

  const columns: ColumnDef<SystemCountRow>[] = [
    {
      id: 'status',
      header: 'status',
      primary: true,
      cell: (r) => <Badge tone={statusTone(r.label)}>{r.label}</Badge>,
      value: (r) => r.label,
    },
    {
      id: 'count',
      header: 'count',
      align: 'right',
      cell: (r) => r.count,
      value: (r) => r.count,
    },
  ]

  return (
    <SystemShell
      title="Storage"
      subtitle="Artifact upload inventory and estimated R2-backed byte usage."
      loading={loading}
      error={error}
      onRefresh={() => void reload()}
    >
      {s ? (
        <>
          <div className="stat-grid">
            <MetricCard
              label="Uploads"
              value={s.uploads_total}
              hint={<Link to="/uploads">Manage uploads</Link>}
            />
            <MetricCard label="Verified bytes" value={fmtBytes(s.bytes_verified)} hint="actual_size" />
            <MetricCard label="Pending bytes" value={fmtBytes(s.bytes_pending)} hint="in-flight" />
            <MetricCard label="Failed / orphaned" value={fmtBytes(s.bytes_failed)} hint="cleanup candidates" />
            <MetricCard label="Object keys" value={s.object_keys} />
            <MetricCard
              label="Releases with files"
              value={s.releases_with_files}
              hint={<Link to="/releases">Releases</Link>}
            />
          </div>

          <ResourceTable
            resourceKey="system-storage-status"
            crumbs={['System', 'Storage']}
            rows={s.uploads_by_status}
            rowKey={(r) => r.label}
            columns={columns}
            searchPlaceholder="Search statuses..."
            selectable={false}
            hideImport
            hideCustomize
            emptyTitle="No upload status rows"
          />

          <div className="grid-2" style={{ marginTop: '0.75rem' }}>
            <section className="panel">
              <h2>Notes</h2>
              <ul className="list">
                {s.notes.map((n) => (
                  <li key={n} className="muted">
                    {n}
                  </li>
                ))}
              </ul>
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
