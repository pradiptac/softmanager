export type Health = { status: string; service: string; phase: string; version?: string }
export type Me = {
  admin_user_id: string
  roles: string[]
  can_write_licenses: boolean
  mfa_enabled?: boolean
}
export type Product = { id: string; product_code: string; name: string; status: string }
export type Customer = {
  id: string
  customer_code: string
  company_name: string
  status: string
}
export type License = {
  id: string
  license_key_hint: string
  customer_id: string
  product_id: string
  license_type: string
  status: string
  activation_limit?: number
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

export const API_BASE = import.meta.env.VITE_API_BASE_URL ?? 'http://127.0.0.1:8787'
