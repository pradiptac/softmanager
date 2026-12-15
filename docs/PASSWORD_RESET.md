# Admin password reset delivery

`POST /api/v1/admin/auth/password/forgot` always returns a generic acceptance message. The one-time token is stored hashed in D1 (1h TTL).

## Production / staging delivery

Configure **at least one** channel (secrets via `wrangler secret put`):

| Secret / var | Purpose |
| --- | --- |
| `RESEND_API_KEY` | Send email through [Resend](https://resend.com) |
| `PASSWORD_RESET_FROM` | From header (var; default `Softmanager <noreply@iotware.store>`) |
| `ADMIN_PUBLIC_BASE_URL` | Link base for `/reset-password?token=…` (set per env in `wrangler.toml`) |
| `PASSWORD_RESET_WEBHOOK_URL` | Alternate: POST `{ event, email, reset_url, expires_at }` |
| `PASSWORD_RESET_WEBHOOK_SECRET` | Optional header `X-Softmanager-Webhook-Secret` |

```bash
cd apps/api-worker
npx wrangler secret put RESEND_API_KEY --env production
# verify domain in Resend; align PASSWORD_RESET_FROM with a verified sender
```

Never set `PASSWORD_RESET_RETURN_TOKEN` on staging/production.

## Local / PoC

`PASSWORD_RESET_RETURN_TOKEN=1` returns `reset_token` in JSON so the SPA can continue without email.

## Auditing

- `admin.password_reset_requested`
- `admin.password_reset_email_sent` / `admin.password_reset_email_failed` (no token in audit payload)
