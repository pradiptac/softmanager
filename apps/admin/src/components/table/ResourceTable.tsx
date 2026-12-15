import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react'
import {
  IconColumns,
  IconDownload,
  IconFilter,
  IconPlus,
  IconSearch,
  IconSliders,
  IconUploadArrow,
  IconChevronDown,
} from '../../icons'
import { Badge } from './Badge'
import { Drawer } from './Dialog'
import { downloadBlob, toCsv } from './format'
import { Pagination } from './Pagination'
import type { ColumnDef, ResourceTableProps, SortDir } from './types'

type ColState = { hidden: string[]; order: string[] }

function loadColState(key: string, columns: ColumnDef<unknown>[]): ColState {
  try {
    const raw = localStorage.getItem(`softmanager.cols.${key}`)
    if (raw) return JSON.parse(raw) as ColState
  } catch {
    /* ignore */
  }
  return {
    order: columns.map((c) => c.id),
    hidden: columns.filter((c) => c.defaultHidden).map((c) => c.id),
  }
}

function loadPageSize(key: string): number {
  const n = Number(localStorage.getItem(`softmanager.pp.${key}`) ?? 50)
  return [25, 50, 100, 200].includes(n) ? n : 50
}

function cellText<T>(col: ColumnDef<T>, row: T): string {
  if (col.value) {
    const v = col.value(row)
    if (v == null) return ''
    return String(v)
  }
  return ''
}

export function ResourceTable<T>({
  resourceKey,
  crumbs,
  rows,
  rowKey,
  columns,
  searchPlaceholder,
  filters = [],
  primaryAction,
  rowActions,
  selectable = true,
  loading,
  emptyTitle,
  message,
  selectionActions,
  onImport,
  hideImport,
  hideCustomize,
}: ResourceTableProps<T>) {
  const [query, setQuery] = useState('')
  const [page, setPage] = useState(1)
  const [pageSize, setPageSize] = useState(() => loadPageSize(resourceKey))
  const [sortId, setSortId] = useState<string | null>(null)
  const [sortDir, setSortDir] = useState<SortDir>('desc')
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const [filterOpen, setFilterOpen] = useState(false)
  const [columnsOpen, setColumnsOpen] = useState(false)
  const [exportOpen, setExportOpen] = useState(false)
  const [importOpen, setImportOpen] = useState(false)
  const [customizeOpen, setCustomizeOpen] = useState(false)
  const [filterValues, setFilterValues] = useState<Record<string, string>>({})
  const [colState, setColState] = useState<ColState>(() =>
    loadColState(resourceKey, columns as ColumnDef<unknown>[]),
  )
  const [importText, setImportText] = useState('')
  const [importFormat, setImportFormat] = useState<'csv' | 'json'>('csv')
  const filterRef = useRef<HTMLDivElement>(null)
  const columnsRef = useRef<HTMLDivElement>(null)
  const exportRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    localStorage.setItem(`softmanager.cols.${resourceKey}`, JSON.stringify(colState))
  }, [colState, resourceKey])

  useEffect(() => {
    localStorage.setItem(`softmanager.pp.${resourceKey}`, String(pageSize))
  }, [pageSize, resourceKey])

  useEffect(() => {
    setPage(1)
  }, [query, filterValues, pageSize, rows])

  useEffect(() => {
    function onDoc(e: MouseEvent) {
      const t = e.target as Node
      if (filterOpen && filterRef.current && !filterRef.current.contains(t)) setFilterOpen(false)
      if (columnsOpen && columnsRef.current && !columnsRef.current.contains(t)) setColumnsOpen(false)
      if (exportOpen && exportRef.current && !exportRef.current.contains(t)) setExportOpen(false)
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === 'Escape') {
        setFilterOpen(false)
        setColumnsOpen(false)
        setExportOpen(false)
        setImportOpen(false)
        setCustomizeOpen(false)
      }
    }
    document.addEventListener('mousedown', onDoc)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('mousedown', onDoc)
      document.removeEventListener('keydown', onKey)
    }
  }, [filterOpen, columnsOpen, exportOpen])

  const colById = useMemo(() => {
    const m = new Map<string, ColumnDef<T>>()
    for (const c of columns) m.set(c.id, c)
    return m
  }, [columns])

  const visibleCols = useMemo(() => {
    const order = colState.order.length ? colState.order : columns.map((c) => c.id)
    return order
      .map((id) => colById.get(id))
      .filter((c): c is ColumnDef<T> => !!c && !colState.hidden.includes(c.id))
  }, [colById, colState, columns])

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    return rows.filter((row) => {
      for (const f of filters) {
        const want = filterValues[f.id]
        if (want && f.getValue(row) !== want) return false
      }
      if (!q) return true
      return columns.some((c) => cellText(c, row).toLowerCase().includes(q))
    })
  }, [rows, query, filters, filterValues, columns])

  const sorted = useMemo(() => {
    if (!sortId) return filtered
    const col = colById.get(sortId)
    if (!col) return filtered
    const copy = [...filtered]
    copy.sort((a, b) => {
      const av = col.value ? col.value(a) : ''
      const bv = col.value ? col.value(b) : ''
      const an = typeof av === 'number' ? av : String(av ?? '').toLowerCase()
      const bn = typeof bv === 'number' ? bv : String(bv ?? '').toLowerCase()
      if (an < bn) return sortDir === 'asc' ? -1 : 1
      if (an > bn) return sortDir === 'asc' ? 1 : -1
      return 0
    })
    return copy
  }, [filtered, sortId, sortDir, colById])

  const total = sorted.length
  const pageCount = Math.max(1, Math.ceil(total / pageSize))
  const safePage = Math.min(page, pageCount)
  const pageRows = sorted.slice((safePage - 1) * pageSize, safePage * pageSize)
  const pageKeys = pageRows.map(rowKey)
  const allSelected = pageKeys.length > 0 && pageKeys.every((k) => selected.has(k))
  const activeFilterCount = Object.values(filterValues).filter(Boolean).length

  function toggleSort(id: string) {
    if (sortId === id) setSortDir((d) => (d === 'asc' ? 'desc' : 'asc'))
    else {
      setSortId(id)
      setSortDir('asc')
    }
  }

  function toggleAll() {
    setSelected((prev) => {
      const next = new Set(prev)
      if (allSelected) pageKeys.forEach((k) => next.delete(k))
      else pageKeys.forEach((k) => next.add(k))
      return next
    })
  }

  function toggleOne(key: string) {
    setSelected((prev) => {
      const next = new Set(prev)
      if (next.has(key)) next.delete(key)
      else next.add(key)
      return next
    })
  }

  function exportRows(format: 'csv' | 'json') {
    const cols = visibleCols
    const data = sorted
    if (format === 'json') {
      const payload = data.map((row) => {
        const o: Record<string, string> = {}
        for (const c of cols) o[c.id] = cellText(c, row)
        return o
      })
      downloadBlob(`${resourceKey}.json`, JSON.stringify(payload, null, 2), 'application/json')
    } else {
      const headers = cols.map((c) => c.header)
      const body = data.map((row) => cols.map((c) => cellText(c, row)))
      downloadBlob(`${resourceKey}.csv`, toCsv(headers, body), 'text/csv')
    }
    setExportOpen(false)
  }

  function setHidden(id: string, hidden: boolean) {
    setColState((prev) => {
      const set = new Set(prev.hidden)
      if (hidden) set.add(id)
      else set.delete(id)
      return { ...prev, hidden: [...set] }
    })
  }

  function resetColumns() {
    setColState({
      order: columns.map((c) => c.id),
      hidden: columns.filter((c) => c.defaultHidden).map((c) => c.id),
    })
  }

  const noun = crumbs[crumbs.length - 1] ?? resourceKey

  return (
    <div className="resource-page">
      <div className="resource-toolbar">
        <div className="toolbar-search">
          <IconSearch size={14} className="toolbar-search-ico" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={searchPlaceholder ?? `Search ${noun.toLowerCase()}...`}
            aria-label={searchPlaceholder ?? `Search ${noun}`}
          />
        </div>

        <div className="toolbar-actions">
          {filters.length > 0 && (
            <div className="menu-anchor" ref={filterRef}>
              <button
                type="button"
                className={`btn-chrome${activeFilterCount ? ' active' : ''}`}
                onClick={() => setFilterOpen((v) => !v)}
                aria-expanded={filterOpen}
              >
                <IconFilter size={13} /> Filter
                {activeFilterCount > 0 ? <span className="count-pill">{activeFilterCount}</span> : null}
              </button>
              {filterOpen && (
                <div className="menu-pop">
                  <div className="menu-title">Filter by</div>
                  {filters.map((f) => (
                    <label key={f.id} className="menu-row">
                      <span>{f.label}</span>
                      <select
                        value={filterValues[f.id] ?? ''}
                        onChange={(e) =>
                          setFilterValues((prev) => ({ ...prev, [f.id]: e.target.value }))
                        }
                      >
                        <option value="">Any</option>
                        {f.options.map((o) => (
                          <option key={o.value} value={o.value}>
                            {o.label}
                          </option>
                        ))}
                      </select>
                    </label>
                  ))}
                  {activeFilterCount > 0 && (
                    <button
                      type="button"
                      className="menu-link"
                      onClick={() => setFilterValues({})}
                    >
                      Clear filters
                    </button>
                  )}
                </div>
              )}
            </div>
          )}

          <div className="menu-anchor" ref={columnsRef}>
            <button
              type="button"
              className="btn-chrome"
              onClick={() => setColumnsOpen((v) => !v)}
              aria-expanded={columnsOpen}
            >
              <IconColumns size={13} /> Columns
            </button>
            {columnsOpen && (
              <div className="menu-pop">
                <div className="menu-title">Visible columns</div>
                {columns.map((c) => (
                  <label key={c.id} className="menu-check">
                    <input
                      type="checkbox"
                      checked={!colState.hidden.includes(c.id)}
                      onChange={(e) => setHidden(c.id, !e.target.checked)}
                    />
                    {c.header}
                  </label>
                ))}
                <button type="button" className="menu-link" onClick={resetColumns}>
                  Reset columns
                </button>
              </div>
            )}
          </div>

          <div className="menu-anchor" ref={exportRef}>
            <button
              type="button"
              className="btn-chrome"
              onClick={() => setExportOpen((v) => !v)}
              aria-expanded={exportOpen}
            >
              <IconDownload size={13} /> Export
            </button>
            {exportOpen && (
              <div className="menu-pop">
                <button type="button" className="menu-item" onClick={() => exportRows('csv')}>
                  CSV
                </button>
                <button type="button" className="menu-item" onClick={() => exportRows('json')}>
                  JSON
                </button>
              </div>
            )}
          </div>

          {!hideImport && (
            <button type="button" className="btn-chrome" onClick={() => setImportOpen(true)}>
              <IconUploadArrow size={13} /> Import
            </button>
          )}

          {!hideCustomize && (
            <button type="button" className="btn-chrome" onClick={() => setCustomizeOpen(true)}>
              <IconSliders size={13} /> Customize
            </button>
          )}
        </div>

        <div className="toolbar-spacer" />

        {primaryAction ? (
          <button
            type="button"
            className="btn-primary"
            disabled={primaryAction.disabled}
            onClick={primaryAction.onClick}
          >
            {primaryAction.plus !== false ? <IconPlus size={13} /> : null}
            {primaryAction.label}
          </button>
        ) : null}
      </div>

      {activeFilterCount > 0 && (
        <div className="filter-chips">
          {filters.map((f) => {
            const v = filterValues[f.id]
            if (!v) return null
            const opt = f.options.find((o) => o.value === v)
            return (
              <button
                key={f.id}
                type="button"
                className="filter-chip"
                onClick={() => setFilterValues((prev) => ({ ...prev, [f.id]: '' }))}
              >
                {f.label} is <Badge tone="accent">{opt?.label ?? v}</Badge>
                <span aria-hidden>×</span>
              </button>
            )
          })}
        </div>
      )}

      {message ? <p className="table-message">{message}</p> : null}

      {selected.size > 0 && (
        <div className="selection-bar">
          <span className="tabular-nums">
            {selected.size === 1 ? '1 selected' : `${selected.size} selected`}
          </span>
          {selectionActions
            ? selectionActions([...selected], () => setSelected(new Set()))
            : null}
          <button type="button" className="menu-link" onClick={() => setSelected(new Set())}>
            Clear all
          </button>
        </div>
      )}

      <div className="data-table-wrap">
        <table className="data-table">
          <thead>
            <tr>
              {selectable && (
                <th className="col-check">
                  <input
                    type="checkbox"
                    checked={allSelected}
                    onChange={toggleAll}
                    aria-label="Select all"
                  />
                </th>
              )}
              {visibleCols.map((c) => {
                const active = sortId === c.id
                return (
                  <th
                    key={c.id}
                    className={c.align === 'right' ? 'num' : undefined}
                    aria-sort={
                      active ? (sortDir === 'asc' ? 'ascending' : 'descending') : 'none'
                    }
                  >
                    {c.sortable !== false ? (
                      <button type="button" className="th-sort" onClick={() => toggleSort(c.id)}>
                        {c.header}
                        {active ? (
                          <IconChevronDown
                            size={10}
                            style={{ transform: sortDir === 'asc' ? 'rotate(180deg)' : undefined }}
                          />
                        ) : null}
                      </button>
                    ) : (
                      c.header
                    )}
                  </th>
                )
              })}
              {rowActions ? <th className="col-actions">actions</th> : null}
            </tr>
          </thead>
          <tbody>
            {loading && (
              <tr>
                <td colSpan={visibleCols.length + (selectable ? 1 : 0) + (rowActions ? 1 : 0)}>
                  <div className="table-empty">Loading…</div>
                </td>
              </tr>
            )}
            {!loading && pageRows.length === 0 && (
              <tr>
                <td colSpan={visibleCols.length + (selectable ? 1 : 0) + (rowActions ? 1 : 0)}>
                  <div className="table-empty">{emptyTitle ?? `No ${noun.toLowerCase()} yet`}</div>
                </td>
              </tr>
            )}
            {!loading &&
              pageRows.map((row) => {
                const key = rowKey(row)
                return (
                  <tr key={key} data-selected={selected.has(key) ? '1' : undefined}>
                    {selectable && (
                      <td className="col-check">
                        <input
                          type="checkbox"
                          checked={selected.has(key)}
                          onChange={() => toggleOne(key)}
                          aria-label={`Select ${key}`}
                        />
                      </td>
                    )}
                    {visibleCols.map((c) => (
                      <td
                        key={c.id}
                        className={[c.primary ? 'cell-primary' : '', c.align === 'right' ? 'num' : '']
                          .filter(Boolean)
                          .join(' ') || undefined}
                      >
                        {c.cell(row)}
                      </td>
                    ))}
                    {rowActions ? <td className="col-actions">{rowActions(row)}</td> : null}
                  </tr>
                )
              })}
          </tbody>
        </table>
      </div>

      <Pagination
        page={safePage}
        pageSize={pageSize}
        total={total}
        onPageChange={setPage}
        onPageSizeChange={(n) => {
          setPageSize(n)
          setPage(1)
        }}
      />

      {importOpen && (
        <Drawer
          title={`Import · ${noun}`}
          onClose={() => setImportOpen(false)}
          footer={
            <div className="drawer-actions">
              <button type="button" className="btn-chrome" onClick={() => setImportOpen(false)}>
                Close
              </button>
              <button
                type="button"
                className="btn-primary"
                disabled={!onImport || !importText.trim()}
                onClick={() => {
                  void onImport?.(importText, importFormat)
                  setImportOpen(false)
                  setImportText('')
                }}
              >
                Import
              </button>
            </div>
          }
        >
          {!onImport ? (
            <p className="muted">
              Bulk import is not wired for this resource yet. Use Export to download the current
              view, or create records with <strong>+ {primaryAction?.label ?? 'New'}</strong>.
            </p>
          ) : (
            <>
              <div className="segmented">
                <button
                  type="button"
                  className={importFormat === 'csv' ? 'on' : ''}
                  onClick={() => setImportFormat('csv')}
                >
                  CSV
                </button>
                <button
                  type="button"
                  className={importFormat === 'json' ? 'on' : ''}
                  onClick={() => setImportFormat('json')}
                >
                  JSON
                </button>
              </div>
              <textarea
                className="import-area"
                rows={12}
                placeholder={importFormat === 'csv' ? 'col_a,col_b\nval,val' : '[{...}]'}
                value={importText}
                onChange={(e) => setImportText(e.target.value)}
              />
            </>
          )}
        </Drawer>
      )}

      {customizeOpen && (
        <Drawer
          title={`Customize ${noun}`}
          subtitle="Edit this table's list configuration. Changes apply live."
          onClose={() => setCustomizeOpen(false)}
          footer={
            <div className="drawer-actions">
              <button type="button" className="btn-chrome" onClick={resetColumns}>
                Reset
              </button>
              <button type="button" className="btn-primary" onClick={() => setCustomizeOpen(false)}>
                Done
              </button>
            </div>
          }
        >
          <section className="customize-section">
            <h3>Visible columns</h3>
            {columns.map((c) => (
              <label key={c.id} className="menu-check">
                <input
                  type="checkbox"
                  checked={!colState.hidden.includes(c.id)}
                  onChange={(e) => setHidden(c.id, !e.target.checked)}
                />
                {c.header}
              </label>
            ))}
          </section>
          <section className="customize-section">
            <h3>Default sort</h3>
            <div className="customize-row">
              <select
                value={sortId ?? ''}
                onChange={(e) => setSortId(e.target.value || null)}
              >
                <option value="">None</option>
                {columns.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.header}
                  </option>
                ))}
              </select>
              <select value={sortDir} onChange={(e) => setSortDir(e.target.value as SortDir)}>
                <option value="asc">Ascending</option>
                <option value="desc">Descending</option>
              </select>
            </div>
          </section>
          <section className="customize-section">
            <h3>Rows per page</h3>
            <select
              value={pageSize}
              onChange={(e) => {
                setPageSize(Number(e.target.value))
                setPage(1)
              }}
            >
              {[25, 50, 100, 200].map((n) => (
                <option key={n} value={n}>
                  {n} / page
                </option>
              ))}
            </select>
          </section>
        </Drawer>
      )}
    </div>
  )
}

export function Muted({ children }: { children: ReactNode }) {
  return <span className="cell-muted">{children}</span>
}

export function Linkish({ children }: { children: ReactNode }) {
  return <span className="cell-link">{children}</span>
}
