# Softmanager C++ SDK

C++17 client implementing the same Softmanager HTTP + Ed25519 lease protocol as the Rust and C# SDKs.

## Supported matrix (tested)

| Item | Value |
| --- | --- |
| Language | C++17 |
| Build | CMake ≥ 3.16 |
| Compiler tested | GCC 13 (Ubuntu 24.04, x86_64) |
| OS tested | Linux x86_64 |
| HTTP/TLS | libcurl (system OpenSSL backend) |
| Crypto | OpenSSL 3 (`EVP` Ed25519 + SHA-256) |
| JSON | nlohmann_json ≥ 3.2 (system package or CMake package) |

Do not assume other compilers/OS until built and tested there.

## Dependencies

```bash
# Debian/Ubuntu
sudo apt-get install -y cmake g++ libssl-dev libcurl4-openssl-dev nlohmann-json3-dev
```

## Build & test

```bash
cd sdks/cpp
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build
ctest --test-dir build --output-on-failure
```

Conformance uses `sdks/shared-test-vectors/signed_lease_ed25519.json`.

## Sample

```bash
./build/softmanager_sample_activate https://api.example REMOTEDESK 'LICENSE-KEY'
```
