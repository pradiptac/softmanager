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

### Automated (Worker)

- Hourly cron (`15 * * * *`) runs license expiry **and** ops threshold checks (`ops_alerts`).
- When `OPS_ALERT_WEBHOOK` is set (Slack/Discord/email bridge), the Worker POSTs a redacted JSON alert if validation failures / ok over 24h exceed **10%** (warning) or **25%** (critical), with at least 5 failures.
- Liveness: `GET /health` · readiness (D1 + R2 binding): `GET /health/ready` (503 when degraded). Point an external uptime check at these URLs.

```bash
npx wrangler secret put OPS_ALERT_WEBHOOK --env production
```

### Cloudflare console (operator)

- Workers → Analytics / Notifications: elevated error rate (map to >1% / >5%).
- D1 & R2 usage: alert or weekly check at 70% / 90% of plan.
- Optional: Cloudflare Health Checks or UptimeRobot on `https://api.iotware.store/health`.

### Admin UI

- System / Analytics panels surface the same counters; suggestions use the 10% / 25% ratios above.
- On-call: redacted audit export — never paste session cookies or license keys into tickets.

See also [DEPLOYMENT.md](./DEPLOYMENT.md), [BACKUP_RECOVERY.md](./BACKUP_RECOVERY.md), and password-reset mailer notes in [SECURITY.md](./SECURITY.md).
