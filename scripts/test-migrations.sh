#!/usr/bin/env bash
# Apply migrations to a clean local D1 database and assert schema constraints.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/apps/api-worker"

DB_NAME="softmanager-poc"
SQL_DIR="$ROOT/database"

run_sql() {
  npx wrangler d1 execute "$DB_NAME" --local --command "$1"
}

run_sql_expect_fail() {
  local label="$1"
  local sql="$2"
  set +e
  local out
  out="$(npx wrangler d1 execute "$DB_NAME" --local --command "$sql" 2>&1)"
  local rc=$?
  set -e
  if [[ "$rc" -eq 0 ]]; then
    echo "expected failure for $label but command succeeded"
    echo "$out"
    exit 1
  fi
  echo "$label: rejected as expected"
}

echo "==> Resetting local D1 state for migration test"
rm -rf .wrangler/state/v3/d1

echo "==> Applying migrations (local)"
npx wrangler d1 migrations apply "$DB_NAME" --local

echo "==> Foreign keys enabled check"
FK_JSON="$(npx wrangler d1 execute "$DB_NAME" --local --command "PRAGMA foreign_keys;" --json)"
echo "$FK_JSON" | python3 -c "
import json,sys
rows=json.load(sys.stdin)
flat=[]
for block in rows:
    flat.extend(block.get('results') or [])
assert flat and int(list(flat[0].values())[0]) == 1, flat
print('foreign_keys=ON')
"

echo "==> Seed development data"
npx wrangler d1 execute "$DB_NAME" --local --file "$SQL_DIR/seeds/dev_seed.sql"

echo "==> Assert core tables exist"
TABLE_JSON="$(npx wrangler d1 execute "$DB_NAME" --local --json --command \
  "SELECT name FROM sqlite_master WHERE type='table' AND name IN ('products','licenses','update_entitlements','license_activations','releases','admin_users','signing_key_metadata') ORDER BY name;")"
echo "$TABLE_JSON" | python3 -c "
import json,sys
rows=json.load(sys.stdin)
names=sorted(r['name'] for block in rows for r in (block.get('results') or []))
expected=['admin_users','license_activations','licenses','products','releases','signing_key_metadata','update_entitlements']
assert names==expected, names
print('tables_ok', names)
"

echo "==> Reject duplicate product_code"
run_sql_expect_fail "unique_product_code" \
  "INSERT INTO products (id, product_code, name, status, created_at, updated_at) VALUES ('x','REMOTEDESK','dup','active','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z');"

echo "==> Reject FK violation on licenses"
run_sql_expect_fail "fk_licenses_customer" \
  "INSERT INTO licenses (id, license_key_hash, license_key_hint, customer_id, product_id, license_type, status, issued_at, starts_at, created_at, updated_at) VALUES ('bad','h','hint','missing-customer','11111111-1111-1111-1111-111111111101','trial','active','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z');"

echo "==> Active activation uniqueness"
run_sql \
  "INSERT INTO license_activations (id, license_id, product_id, device_id, device_fingerprint_hash, status, activated_at, created_at, updated_at) VALUES ('act1','55555555-5555-5555-5555-555555555501','11111111-1111-1111-1111-111111111101','device-a','fp-a','active','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z');"

run_sql_expect_fail "active_device_uniqueness" \
  "INSERT INTO license_activations (id, license_id, product_id, device_id, device_fingerprint_hash, status, activated_at, created_at, updated_at) VALUES ('act2','55555555-5555-5555-5555-555555555501','11111111-1111-1111-1111-111111111101','device-a','fp-a2','active','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z','2026-01-01T00:00:00.000Z');"

echo "Migration tests passed."
