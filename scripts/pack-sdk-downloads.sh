#!/usr/bin/env bash
# Pack client SDKs into apps/admin/public/sdk/ for admin SPA download links.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/apps/admin/public/sdk"
mkdir -p "$OUT"
rm -f "$OUT"/softmanager-sdk-*.zip

(cd "$ROOT/sdks/go" && zip -qr "$OUT/softmanager-sdk-go.zip" . -x '*_test.go')
(cd "$ROOT/sdks/csharp" && zip -qr "$OUT/softmanager-sdk-csharp.zip" \
  Softmanager.Sdk Softmanager.Sdk.Sample Softmanager.sln README.md \
  -x '*/bin/*' -x '*/obj/*')
(cd "$ROOT/sdks/cpp" && zip -qr "$OUT/softmanager-sdk-cpp.zip" \
  CMakeLists.txt README.md include src examples tests -x '*/build/*')
(cd "$ROOT/crates/rust-sdk" && zip -qr "$OUT/softmanager-sdk-rust.zip" . -x '*/target/*')
(cd "$ROOT/sdks/shared-test-vectors" && zip -qr "$OUT/softmanager-sdk-test-vectors.zip" .)

echo "SDK downloads written to $OUT"
ls -la "$OUT"
