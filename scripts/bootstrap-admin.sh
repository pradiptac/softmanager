#!/usr/bin/env bash
# Bootstrap a super_admin into a remote D1 env. Password is generated and stored
# only as a Cloudflare Worker secret BOOTSTRAP_ADMIN_PASSWORD (not in git).
set -euo pipefail

ENV_NAME="${1:?usage: bootstrap-admin.sh <staging|production> [email]}"
EMAIL="${2:-admin@iotware.store}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/apps/api-worker"

case "$ENV_NAME" in
  staging|production) ;;
  *) echo "env must be staging or production" >&2; exit 1 ;;
esac

DB_NAME="softmanager-${ENV_NAME/production/prod}"
if [[ "$ENV_NAME" == "production" ]]; then DB_NAME="softmanager-prod"; fi
if [[ "$ENV_NAME" == "staging" ]]; then DB_NAME="softmanager-staging"; fi

echo "Applying RBAC seed on $DB_NAME ($ENV_NAME)"
npx wrangler d1 execute "$DB_NAME" --env "$ENV_NAME" --remote --file=../../database/seeds/rbac_bootstrap.sql

TMP=$(mktemp -d)
chmod 700 "$TMP"
PASS=$(openssl rand -base64 24 | tr -d '/+=' | head -c 28)
echo -n "$PASS" > "$TMP/pass"

echo "Hashing password via auth-core"
HASH=$(cd "$ROOT" && cargo run -q -p auth-core --example hash_password -- "$PASS")
USER_ID=$(python3 - <<'PY'
import uuid; print(str(uuid.uuid4()))
PY
)
NOW=$(date -u +"%Y-%m-%dT%H:%M:%S.000Z")

SQL="$TMP/user.sql"
cat > "$SQL" <<EOF
INSERT OR REPLACE INTO admin_users (id, email, password_hash, status, mfa_enabled, created_at, updated_at)
VALUES ('$USER_ID', '$EMAIL', '$HASH', 'active', 0, '$NOW', '$NOW');
INSERT OR IGNORE INTO admin_user_roles (admin_user_id, admin_role_id, assigned_at)
VALUES ('$USER_ID', '88888888-8888-8888-8888-888888888801', '$NOW');
EOF

npx wrangler d1 execute "$DB_NAME" --env "$ENV_NAME" --remote --file="$SQL"
# Cloudflare secrets are write-only; print the one-time password for the operator.
npx wrangler secret put BOOTSTRAP_ADMIN_PASSWORD --env "$ENV_NAME" < "$TMP/pass" >/dev/null

echo "Bootstrap admin ready on $ENV_NAME"
echo "  email: $EMAIL"
echo "  one-time password: $PASS"
echo "  also stored as Worker secret BOOTSTRAP_ADMIN_PASSWORD (not readable back from Cloudflare)"
echo "  next: login → mfa/setup → mfa/confirm → rotate password → delete BOOTSTRAP_ADMIN_PASSWORD secret"
rm -rf "$TMP"
