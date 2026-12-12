#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/apps/api-worker"
npm ci
npx wrangler d1 migrations apply softmanager-poc --local
exec npx wrangler dev --local --port 8787 --env development
