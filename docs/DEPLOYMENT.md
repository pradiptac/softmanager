# Deployment

## Environments

| Environment | Worker name | D1 | R2 | Secrets |
| --- | --- | --- | --- | --- |
| Local | `wrangler dev --local` | local Miniflare DB | local R2 | `.dev.vars` (gitignored) |
| Development | `softmanager-api-dev` | `softmanager-poc` | `softmanager-poc-artifacts` | CF dashboard / `wrangler secret` |
| Staging | `softmanager-api-staging` | `softmanager-staging` (create before use) | `softmanager-staging-artifacts` | separate |
| Production | `softmanager-api-prod` | `softmanager-prod` (create before use) | `softmanager-prod-artifacts` | separate |

Configured in [`apps/api-worker/wrangler.toml`](../apps/api-worker/wrangler.toml) as `[env.development]`, `[env.staging]`, `[env.production]`.

Never reuse production signing keys or admin sessions in development.

## Required secrets (Cloud Agent / CI)

- `CLOUDFLARE_API_TOKEN` — Edit on Workers Scripts, D1, R2; Account Settings Read
- `CLOUDFLARE_ACCOUNT_ID`

## Deploy development (current Phase 0/1 resources)

```bash
cd apps/api-worker
npx wrangler d1 migrations apply softmanager-poc --remote
npx wrangler deploy
# optional named env once staging/prod IDs are real:
# npx wrangler deploy --env development
```

Live (default config): https://softmanager-api.technoware.workers.dev

Staging/production placeholder database IDs must be replaced after `wrangler d1 create` / `wrangler r2 bucket create`.

## Admin (Cloudflare Pages — later)

Phase 1 ships a Vite build only. Pages project wiring lands with admin auth (Phase 4+).
