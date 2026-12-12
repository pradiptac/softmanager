#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> cargo test"
cargo test --workspace

echo "==> crypto-core wasm build"
cargo build -p crypto-core --target wasm32-unknown-unknown

echo "==> worker-build"
(cd apps/api-worker && worker-build --release)

echo "==> admin build"
(cd apps/admin && npm ci && npm run build)

echo "==> D1 migrations"
./scripts/test-migrations.sh

echo "All checks passed."
