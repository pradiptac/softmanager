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

## Cloudflare Pages

`wrangler.toml` points `pages_build_output_dir` at `dist/`. Production/staging builds must set `VITE_API_BASE_URL` to the matching Worker origin. Prefer the **Deploy admin (Pages)** GitHub Action (`workflow_dispatch`) once Environments and Cloudflare secrets are configured — see [DEPLOYMENT.md](../../docs/DEPLOYMENT.md).
