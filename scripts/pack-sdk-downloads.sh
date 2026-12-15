#!/usr/bin/env bash
# Pack client SDKs into apps/admin/public/sdk/ for admin SPA download links.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/apps/admin/public/sdk"
STAGING="$(mktemp -d "${TMPDIR:-/tmp}/softmanager-sdk-pack.XXXXXX")"
cleanup() { rm -rf "$STAGING"; }
trap cleanup EXIT
mkdir -p "$OUT"
rm -f "$OUT"/softmanager-sdk-*.zip

(cd "$ROOT/sdks/go" && zip -qr "$OUT/softmanager-sdk-go.zip" . -x '*_test.go')
(cd "$ROOT/sdks/csharp" && zip -qr "$OUT/softmanager-sdk-csharp.zip" \
  Softmanager.Sdk Softmanager.Sdk.Sample Softmanager.sln README.md \
  -x '*/bin/*' -x '*/obj/*')
(cd "$ROOT/sdks/cpp" && zip -qr "$OUT/softmanager-sdk-cpp.zip" \
  CMakeLists.txt README.md include src examples tests -x '*/build/*')
(cd "$ROOT/sdks/swift" && zip -qr "$OUT/softmanager-sdk-swift.zip" \
  Package.swift README.md Sources Tests -x '*/.build/*')
(cd "$ROOT/sdks/kotlin" && zip -qr "$OUT/softmanager-sdk-kotlin.zip" \
  README.md build.gradle.kts settings.gradle.kts src -x '*/build/*' -x '*/.gradle/*')
(cd "$ROOT/sdks/shared-test-vectors" && zip -qr "$OUT/softmanager-sdk-test-vectors.zip" .)

# Rust SDK is a path-dependent workspace member. Ship a mini-workspace so the
# ZIP compiles outside the monorepo (sibling crates are required).
RUST_STAGE="$STAGING/softmanager-sdk-rust"
mkdir -p "$RUST_STAGE/crates"
for crate in api-contracts crypto-core domain licensing-core update-core rust-sdk; do
  rsync -a --exclude target --exclude '*.rs.bk' \
    "$ROOT/crates/$crate/" "$RUST_STAGE/crates/$crate/"
done

cat >"$RUST_STAGE/Cargo.toml" <<'EOF'
[workspace]
resolver = "2"
members = [
    "crates/api-contracts",
    "crates/crypto-core",
    "crates/domain",
    "crates/licensing-core",
    "crates/update-core",
    "crates/rust-sdk",
]

[workspace.package]
edition = "2021"
license = "UNLICENSED"
publish = false

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
EOF

cat >"$RUST_STAGE/README.md" <<'EOF'
# Softmanager Rust SDK

Self-contained Cargo workspace for embedding Softmanager licensing and updates
in a Rust desktop app.

## Contents

| Crate | Role |
| --- | --- |
| `rust-sdk` | Client: activate / validate / leases / update check + download authorize |
| `api-contracts` | Shared request/response types |
| `crypto-core` | Ed25519 + SHA-256 |
| `domain` | Product / entity identifiers |
| `licensing-core` | Lease verification helpers |
| `update-core` | Update eligibility / delta helpers |

## Quick start (this ZIP)

```bash
# from the unzipped folder
cargo check -p rust-sdk
LICENSE_KEY=… API_BASE=https://api.iotware.store PRODUCT_CODE=YOUR_PRODUCT \
  cargo run -p rust-sdk --example sample_activate
```

## Use as a path dependency

Unzip next to your app (or vendor under `third_party/`) and depend on the client:

```toml
# your-app/Cargo.toml
[dependencies]
rust-sdk = { path = "../softmanager-sdk-rust/crates/rust-sdk" }
```

`rust-sdk` pulls the sibling crates via relative `path` deps inside this workspace.

## Use via Git (no ZIP)

```toml
[dependencies]
rust-sdk = { git = "https://github.com/pradiptac/softmanager.git" }
```

Cargo fetches the monorepo and resolves the workspace path crates automatically.

## API bases

- Production: `https://api.iotware.store`
- Staging: `https://api-staging.iotware.store`

Docs: https://github.com/pradiptac/softmanager/blob/main/docs/SDK_RUST.md
EOF

# Prefer production defaults in the packaged sample.
if [[ -f "$RUST_STAGE/crates/rust-sdk/examples/sample_activate.rs" ]]; then
  sed -i \
    -e 's|https://softmanager-api.technoware.workers.dev|https://api.iotware.store|g' \
    "$RUST_STAGE/crates/rust-sdk/examples/sample_activate.rs"
fi

(cd "$RUST_STAGE" && zip -qr "$OUT/softmanager-sdk-rust.zip" . -x '*/target/*')

echo "SDK downloads written to $OUT"
ls -la "$OUT"
