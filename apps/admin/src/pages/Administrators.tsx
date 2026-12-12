import { useCallback, useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { apiJson, errMessage } from '../api'
import { useAuth } from '../auth'
import {
  Badge,
  CreateDialog,
  Linkish,
  Muted,
  ResourceTable,
  StatusCheck,
  statusTone,
  type ColumnDef,
  type FilterDef,
} from '../components/table'
import type { AdminRole, AdminUser } from '../types'

export function AdministratorsPage() {
  const { me } = useAuth()
  const [items, setItems] = useState<AdminUser[]>([])
  const [roles, setRoles] = useState<AdminRole[]>([])
  const [email, setEmail] = useState('')
  const [roleCode, setRoleCode] = useState('support_operator')
  const [tempPassword, setTempPassword] = useState('')
  const [issuedPassword, setIssuedPassword] = useState<string | null>(null)
  const [message, setMessage] = useState('')
  const [open, setOpen] = useState(false)

  const load = useCallback(async () => {
    if (!me?.can_write_admins) {
      setItems([])
      setRoles([])
      return
    }
    const [admins, roleList] = await Promise.all([
      apiJson<{ items: AdminUser[] }>('/api/v1/admin/admins'),
      apiJson<{ items: AdminRole[] }>('/api/v1/admin/roles'),
    ])
    if (admins.ok) setItems(admins.data?.items ?? [])
    else setMessage(errMessage(admins.data, admins.status))
    if (roleList.ok) {
      const list = roleList.data?.items ?? []
      setRoles(list)
      setRoleCode((cur) =>
        list.some((r) => r.role_code === cur) ? cur : list[0]?.role_code || cur,
      )
    }
  }, [me?.can_write_admins])

  useEffect(() => {
    void load()
  }, [load])

  async function onCreate(_e: FormEvent) {
    setMessage('')
    setIssuedPassword(null)
    const body: Record<string, unknown> = {
      email,
      role_code: roleCode,
    }
    if (tempPassword.trim()) body.temporary_password = tempPassword.trim()
    const res = await apiJson<{ temporary_password?: string }>('/api/v1/admin/admins', {
      method: 'POST',
      body: JSON.stringify(body),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setIssuedPassword(res.data?.temporary_password ?? null)
    setEmail('')
    setTempPassword('')
    setOpen(false)
    setMessage('Administrator created — copy the temporary password now.')
    await load()
  }

  async function setStatus(id: string, status: string) {
    setMessage('')
    const res = await apiJson(`/api/v1/admin/admins/${id}/status`, {
      method: 'POST',
      body: JSON.stringify({ status }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setMessage(`Status set to ${status}`)
    await load()
  }

  async function setRole(id: string, nextRole: string) {
    setMessage('')
    const res = await apiJson(`/api/v1/admin/admins/${id}/role`, {
      method: 'POST',
      body: JSON.stringify({ role_code: nextRole }),
    })
    if (!res.ok) {
      setMessage(errMessage(res.data, res.status))
      return
    }
    setMessage(`Role set to ${nextRole}`)
    await load()
  }

  const columns: ColumnDef<AdminUser>[] = [
    {
      id: 'id',
      header: 'id',
      cell: (r) => <Linkish>{r.id.slice(0, 8)}</Linkish>,
      value: (r) => r.id,
    },
    {
      id: 'email',
      header: 'email',
      primary: true,
      cell: (r) => r.email,
      value: (r) => r.email,
    },
    {
      id: 'roles',
      header: 'roles',
      cell: (r) => (
        <span className="row-actions">
          {r.roles.length ? (
            r.roles.map((role) => (
              <Badge key={role} tone="accent">
                {role}
              </Badge>
            ))
          ) : (
            <Muted>—</Muted>
          )}
        </span>
      ),
      value: (r) => r.roles.join(','),
    },
    {
      id: 'mfa',
      header: 'mfa',
      cell: (r) => <StatusCheck active={r.mfa_enabled} />,
      value: (r) => (r.mfa_enabled ? 1 : 0),
    },
    {
      id: 'status',
      header: 'status',
      cell: (r) => <Badge tone={statusTone(r.status)}>{r.status}</Badge>,
      value: (r) => r.status,
    },
    {
      id: 'active',
      header: 'active',
      cell: (r) => <StatusCheck active={r.status.toLowerCase() === 'active'} />,
      value: (r) => (r.status.toLowerCase() === 'active' ? 1 : 0),
    },
  ]

  const filters: FilterDef<AdminUser>[] = [
    {
      id: 'status',
      label: 'Status',
      options: [...new Set(items.map((i) => i.status))].map((s) => ({ value: s, label: s })),
      getValue: (r) => r.status,
    },
  ]

  if (!me?.can_write_admins) {
    return (
      <div className="panel">
        <h2>Administrators</h2>
        <p className="muted">Requires the <code>admins.write</code> permission (super_admin).</p>
      </div>
    )
  }

  return (
    <>
      {issuedPassword ? (
        <p className="panel" style={{ marginBottom: '0.75rem' }}>
          <strong>Temporary password (once):</strong> <code>{issuedPassword}</code>
        </p>
      ) : null}
      <ResourceTable
        resourceKey="administrators"
        crumbs={['Account', 'Administrators']}
        rows={items}
        rowKey={(r) => r.id}
        columns={columns}
        filters={filters}
        searchPlaceholder="Search administrators..."
        message={message}
        primaryAction={{
          label: 'New administrator',
          onClick: () => setOpen(true),
        }}
        rowActions={(r) => (
          <div className="row-actions">
            {r.status === 'active' ? (
              <button type="button" onClick={() => void setStatus(r.id, 'disabled')}>
                Disable
              </button>
            ) : (
              <button type="button" onClick={() => void setStatus(r.id, 'active')}>
                Enable
              </button>
            )}
            <select
              aria-label={`Role for ${r.email}`}
              value={r.roles[0] ?? ''}
              onChange={(e) => void setRole(r.id, e.target.value)}
              disabled={r.id === me.admin_user_id}
            >
              {roles.map((role) => (
                <option key={role.id} value={role.role_code}>
                  {role.role_code}
                </option>
              ))}
            </select>
          </div>
        )}
      />
      <CreateDialog
        title="New administrator"
        open={open}
        onClose={() => setOpen(false)}
        onSubmit={onCreate}
        submitLabel="Create administrator"
      >
        <label>
          Email
          <input
            type="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
          />
        </label>
        <label>
          Role
          <select value={roleCode} onChange={(e) => setRoleCode(e.target.value)} required>
            {roles.map((r) => (
              <option key={r.id} value={r.role_code}>
                {r.role_code} — {r.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Temporary password
          <input
            type="text"
            value={tempPassword}
            onChange={(e) => setTempPassword(e.target.value)}
            placeholder="Leave blank to auto-generate"
            autoComplete="new-password"
          />
        </label>
      </CreateDialog>
    </>
  )
}
