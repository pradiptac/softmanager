import { API_BASE } from './types'

export async function apiJson<T>(
  path: string,
  init?: RequestInit,
): Promise<{ ok: boolean; status: number; data: T | null }> {
  const res = await fetch(`${API_BASE}${path}`, {
    credentials: 'include',
    ...init,
    headers: {
      ...(init?.body ? { 'content-type': 'application/json' } : {}),
      ...init?.headers,
    },
  })
  const data = (await res.json().catch(() => null)) as T | null
  return { ok: res.ok, status: res.status, data }
}

export function errMessage(data: unknown, status: number): string {
  const d = data as { error?: { message?: string } } | null
  return d?.error?.message ?? `HTTP ${status}`
}
