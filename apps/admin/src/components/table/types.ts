import type { ReactNode } from 'react'

export type SortDir = 'asc' | 'desc'

export type ColumnDef<T> = {
  id: string
  header: string
  /** Cell renderer */
  cell: (row: T) => ReactNode
  /** Plain text for search / export / sort */
  value?: (row: T) => string | number | boolean | null | undefined
  sortable?: boolean
  defaultHidden?: boolean
  align?: 'left' | 'right'
  /** Emphasize primary label cells */
  primary?: boolean
}

export type FilterDef<T> = {
  id: string
  label: string
  options: { value: string; label: string }[]
  getValue: (row: T) => string
}

export type PrimaryAction = {
  label: string
  onClick: () => void
  disabled?: boolean
  /** Default true for "+ New …" actions */
  plus?: boolean
}

export type ResourceTableProps<T> = {
  resourceKey: string
  /** Breadcrumb segments, e.g. ['Licensing', 'Customers'] */
  crumbs: string[]
  rows: T[]
  rowKey: (row: T) => string
  columns: ColumnDef<T>[]
  searchPlaceholder?: string
  filters?: FilterDef<T>[]
  primaryAction?: PrimaryAction
  /** Optional row action buttons rendered in a trailing column */
  rowActions?: (row: T) => ReactNode
  /** Enable selection checkboxes */
  selectable?: boolean
  loading?: boolean
  emptyTitle?: string
  message?: string
  /** Extra actions shown in the selection bar (selected ids passed in). */
  selectionActions?: (selectedIds: string[], clear: () => void) => ReactNode
  /** Called when Import is confirmed with parsed text */
  onImport?: (text: string, format: 'csv' | 'json') => void | Promise<void>
  /** Hide Import button entirely */
  hideImport?: boolean
  /** Hide Customize button */
  hideCustomize?: boolean
}
