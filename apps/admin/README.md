# Softmanager Admin

React + TypeScript (Vite) control-plane UI with a Cartapel-inspired sidebar shell
(grouped nav, dashboard tiles, dark chrome), password change / forgot-reset flows,
and ZIP downloads for Rust / Go / C# / C++ SDKs. Talks only to Softmanager’s REST API —
not the Cartapel binary (see [ADMIN_UI_AUDIT.md](../../docs/ADMIN_UI_AUDIT.md)).

SDK archives are packed into `public/sdk/` by `scripts/pack-sdk-downloads.sh` on `npm run build`.

```bash
npm ci
cp .env.example .env
npm run dev
npm run build
```

`VITE_API_BASE_URL` defaults to `http://127.0.0.1:8787`.

## Deploy

- **Custom domains (preferred):** Worker Assets configs `wrangler.prod.toml` / `wrangler.staging.toml` → `admin.iotware.store` / `admin-staging.iotware.store`. Build with matching `VITE_API_BASE_URL` (`https://api.iotware.store` or `https://api-staging.iotware.store`).
- **Pages fallback:** `wrangler.toml` (`pages_build_output_dir = dist/`) and the **Deploy admin (Pages)** GitHub Action — see [DEPLOYMENT.md](../../docs/DEPLOYMENT.md).
