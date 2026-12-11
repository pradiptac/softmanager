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
