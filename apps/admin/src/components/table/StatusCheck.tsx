import { IconCheck, IconX } from '../../icons'

export function StatusCheck({ active }: { active: boolean }) {
  return active ? (
    <IconCheck size={14} className="status-check ok" />
  ) : (
    <IconX size={14} className="status-check off" />
  )
}
