import type { FormEvent, ReactNode } from 'react'
import { Dialog } from './Dialog'

export function CreateDialog({
  title,
  open,
  onClose,
  onSubmit,
  children,
  submitLabel = 'Create',
  busy,
}: {
  title: string
  open: boolean
  onClose: () => void
  onSubmit: (e: FormEvent) => void | Promise<void>
  children: ReactNode
  submitLabel?: string
  busy?: boolean
}) {
  if (!open) return null
  return (
    <Dialog title={title} onClose={onClose}>
      <form
        className="stack"
        onSubmit={(e) => {
          e.preventDefault()
          void onSubmit(e)
        }}
      >
        {children}
        <div className="drawer-actions">
          <button type="button" className="btn-chrome" onClick={onClose} disabled={busy}>
            Cancel
          </button>
          <button type="submit" className="btn-primary" disabled={busy}>
            {submitLabel}
          </button>
        </div>
      </form>
    </Dialog>
  )
}
