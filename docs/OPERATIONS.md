# Analytics, audit, and operations (Phase 17)

## Admin APIs

| Route | Permission | Purpose |
| --- | --- | --- |
| `GET /api/v1/admin/analytics/summary` | `audit.read` | D1-derived counters |
| `GET /api/v1/admin/audit` | `audit.read` | Paginated audit history (`action`, `entity_type`, `since`, `until`, `limit`, `offset`) |
| `GET /api/v1/admin/audit/export` | `audit.read` | Cap 1000 rows; `before_json`/`after_json` always redacted |

Never log or export secrets, license keys, private download URLs, or credentials.

## Retention

Default audit retention target: **90 days**. Operators should schedule D1 cleanup of `audit_logs` / expired `download_tokens` older than retention. Export responses advertise `retention_days`.

## Alert thresholds (document / monitor)

| Signal | Warning | Critical |
| --- | --- | --- |
| Validation failures (24h) / ok ratio | > 10% | > 25% |
| Download authorizations spike vs 7d baseline | > 3× | > 10× |
| Worker error rate | > 1% | > 5% |
| D1 storage / rows | 70% plan | 90% plan |
| R2 usage | 70% plan | 90% plan |

Wire these into Cloudflare analytics / external monitors; the admin summary surfaces the raw counters for investigation.

## Monitoring hooks

- Cloudflare Workers analytics: request success rate, CPU time, errors.
- D1/R2 usage dashboards vs plan quotas (see thresholds above).
- Alert when `validation_failures_24h / max(validations_ok_24h,1)` exceeds warning ratio.
- On-call: use admin **Operations** panel + redacted audit export; never paste session cookies or license keys into tickets.

See also [DEPLOYMENT.md](./DEPLOYMENT.md) and [BACKUP_RECOVERY.md](./BACKUP_RECOVERY.md).
