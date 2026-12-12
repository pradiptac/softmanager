# C++ SDK (Phase 15)

Location: [`sdks/cpp/`](../sdks/cpp/).

## Matrix (tested)

GCC 13 · C++17 · CMake 3.16+ · Linux x86_64 · OpenSSL 3 · libcurl · nlohmann_json.

## Features

Typed models, libcurl HTTP/TLS, offline Ed25519 lease verification (canonical JSON), device binding, entitlements, update check, artifact SHA-256, `LeaseStore` abstraction, explicit `softmanager::Error`.

```bash
cd sdks/cpp
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build && ctest --test-dir build --output-on-failure
```
