export type Health = { status: string; service: string; phase: string; version?: string }
export type Me = {
  admin_user_id: string
  email?: string
  roles: string[]
  can_write_licenses: boolean
  can_write_products?: boolean
  can_write_releases?: boolean
  can_write_admins?: boolean
  mfa_enabled?: boolean
}
export type Product = { id: string; product_code: string; name: string; status: string }
export type LicensePlan = {
  id: string
  product_id: string
  name: string
  license_model: string
  default_activation_limit?: number | null
  default_user_limit?: number | null
  default_duration_days?: number | null
  grace_days?: number | null
  configuration_json?: string | null
  status: string
  created_at?: string
  updated_at?: string
}
export type ProductPlatform = {
  id: string
  product_id: string
  os: string
  architecture: string
  installer_type?: string | null
  is_supported: number
  created_at?: string
}
export type ReleaseChannel = {
  id: string
  product_id: string
  channel_code: string
  name: string
  status: string
  created_at?: string
}
export type AdminUser = {
  id: string
  email: string
  status: string
  mfa_enabled: boolean
  roles: string[]
  created_at: string
  updated_at: string
}
export type AdminRole = {
  id: string
  role_code: string
  name: string
  description?: string | null
}
export type Customer = {
  id: string
  customer_code: string
  company_name: string
  email?: string | null
  contact_name?: string | null
  status: string
}
export type License = {
  id: string
  license_key_hint: string
  customer_id: string
  product_id: string
  license_plan_id?: string | null
  license_type: string
  status: string
  activation_limit?: number
  user_limit?: number | null
  grace_days?: number | null
  starts_at?: string
  expires_at?: string | null
  update_ends_at?: string | null
  allowed_channels?: string[] | null
  features?: string[] | null
}
export type Activation = {
  id: string
  license_id: string
  device_id: string
  device_name?: string
  os?: string
  status: string
  activated_at: string
  last_validated_at?: string
}
export type SigningKey = {
  key_id: string
  public_key: string
  status: string
  algorithm: string
}
export type UploadItem = {
  id: string
  file_name: string
  object_key: string
  status: string
  actual_sha256?: string
}
export type ReleaseItem = {
  id: string
  version: string
  platform: string
  architecture: string
  status: string
  validated_at?: string
  mandatory?: number
  minimum_supported_version?: string | null
  channel_id?: string
}
export type AnalyticsSummary = {
  products: number
  customers: number
  licenses_by_status: { label: string; count: number }[]
  activations_active: number
  validations_ok_24h: number
  validation_failures_24h: number
  releases_by_channel: { label: string; count: number }[]
  download_authorizations_24h: number
  update_results_24h: number
  artifact_uploads: number
  notes: string[]
}
export type AuditItem = {
  id: string
  action: string
  entity_type: string
  entity_id?: string
  created_at: string
  request_id?: string
}

export type SystemSuggestion = {
  severity: 'good' | 'info' | 'warn' | 'critical' | string
  title: string
  detail: string
}

export type SystemCountRow = { label: string; count: number }

export type SystemServerInfo = {
  status: string
  service: string
  version: string
  phase: string
  worker_name: string
  runtime: string
  region_hint: string
  require_admin_mfa: boolean
  password_reset_return_token: boolean
  d1_bound: boolean
  r2_bound: boolean
  checked_at_ms: number
  suggestions: SystemSuggestion[]
}

export type SystemStorageInfo = {
  uploads_total: number
  uploads_by_status: SystemCountRow[]
  bytes_verified: number
  bytes_pending: number
  bytes_failed: number
  object_keys: number
  releases_with_files: number
  notes: string[]
  suggestions: SystemSuggestion[]
}

export type SystemIoInfo = {
  window: string
  validations_ok: number
  validations_failed: number
  download_authorizations: number
  update_results: number
  audit_events: number
  activation_attempts: number
  uploads_completed: number
  license_events: number
  notes: string[]
  suggestions: SystemSuggestion[]
}

export type SystemStatus = {
  server: SystemServerInfo
  storage: SystemStorageInfo
  io: SystemIoInfo
}

export type DiagnosticEntry = {
  id: string
  created_at: string
  source: string
  severity: string
  category: string
  summary: string
  detail: string
  entity_type?: string | null
  entity_id?: string | null
  request_id?: string | null
}

export type DiagnosticsResponse = {
  generated_at_ms: number
  window_hours: number
  items: DiagnosticEntry[]
  notes: string[]
}

export const API_BASE = import.meta.env.VITE_API_BASE_URL ?? 'http://127.0.0.1:8787'
