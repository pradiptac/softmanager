import type { ReactNode } from 'react'

const TONE: Record<string, string> = {
  default: 'badge',
  accent: 'badge badge-accent',
  good: 'badge badge-good',
  warn: 'badge badge-warn',
  critical: 'badge badge-critical',
  muted: 'badge badge-muted',
}

export function Badge({
  children,
  tone = 'default',
}: {
  children: ReactNode
  tone?: keyof typeof TONE
}) {
  return <span className={TONE[tone] ?? TONE.default}>{children}</span>
}

export function statusTone(status: string): keyof typeof TONE {
  const s = status.toLowerCase()
  if (['active', 'published', 'verified', 'ok', 'enabled', 'good'].includes(s)) return 'good'
  if (['draft', 'pending', 'trial', 'suspended', 'warn', 'warning', 'info'].includes(s))
    return s === 'info' ? 'muted' : 'warn'
  if (['revoked', 'disabled', 'failed', 'critical', 'inactive'].includes(s)) return 'critical'
  if (['pro', 'stable'].includes(s)) return 'accent'
  return 'default'
}
