#!/usr/bin/env bash
# Repeatable API smoke checks (Phase 20). Does not claim production readiness.
set -euo pipefail

BASE="${1:-${SMOKE_API_BASE:-https://softmanager-api.technoware.workers.dev}}"
BASE="${BASE%/}"

echo "Smoke against $BASE"

code=$(curl -fsS -o /tmp/sm-health.json -w '%{http_code}' "$BASE/health")
test "$code" = "200"
echo "  /health $code $(tr -d '\n' </tmp/sm-health.json)"

poc=$(curl -sS -o /dev/null -w '%{http_code}' "$BASE/poc/d1" || true)
test "$poc" = "404"
echo "  /poc/d1 $poc (expect 404)"

me=$(curl -sS -o /dev/null -w '%{http_code}' "$BASE/api/v1/admin/auth/me" || true)
test "$me" = "401"
echo "  /api/v1/admin/auth/me $me (expect 401)"

keys=$(curl -fsS -o /tmp/sm-keys.json -w '%{http_code}' "$BASE/api/v1/keys/lease")
test "$keys" = "200"
echo "  /api/v1/keys/lease $keys"

bad=$(curl -sS -o /tmp/sm-login.json -w '%{http_code}' \
  -X POST "$BASE/api/v1/admin/auth/login" \
  -H 'content-type: application/json' \
  -d '{}' || true)
# Prefer 400; older deploys may still 500 until Phase 20 Worker is published.
if [[ "$bad" != "400" && "$bad" != "500" ]]; then
  echo "unexpected login status $bad" >&2
  exit 1
fi
echo "  POST /api/v1/admin/auth/login empty body → $bad"

echo "Smoke OK (PoC/dev). Not a production cutover."
