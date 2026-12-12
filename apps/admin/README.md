# Softmanager Admin

React + TypeScript (Vite) control-plane UI.

Phase 1: buildable shell that probes `GET /health` on the API Worker.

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
