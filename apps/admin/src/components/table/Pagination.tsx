import { IconChevronDown } from '../../icons'
import { fmtInt } from './format'

const PAGE_SIZES = [25, 50, 100, 200]

export function Pagination({
  page,
  pageSize,
  total,
  onPageChange,
  onPageSizeChange,
}: {
  page: number
  pageSize: number
  total: number
  onPageChange: (page: number) => void
  onPageSizeChange: (size: number) => void
}) {
  const from = total === 0 ? 0 : (page - 1) * pageSize + 1
  const to = Math.min(page * pageSize, total)
  const atStart = page <= 1
  const atEnd = to >= total

  return (
    <div className="table-pagination">
      <span className="tabular-nums">
        {fmtInt(from)}–{fmtInt(to)} of {fmtInt(total)}
      </span>
      <div className="pagination-controls">
        <label className="page-size">
          <select
            value={pageSize}
            onChange={(e) => onPageSizeChange(Number(e.target.value))}
            aria-label={`${pageSize} / page`}
          >
            {PAGE_SIZES.map((n) => (
              <option key={n} value={n}>
                {n} / page
              </option>
            ))}
          </select>
          <IconChevronDown size={12} className="page-size-chevron" />
        </label>
        <button type="button" className="btn-chrome" disabled={atStart} onClick={() => onPageChange(page - 1)}>
          Previous
        </button>
        <button type="button" className="btn-chrome" disabled={atEnd} onClick={() => onPageChange(page + 1)}>
          Next
        </button>
      </div>
    </div>
  )
}
