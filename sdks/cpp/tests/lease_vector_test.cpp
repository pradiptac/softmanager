#include "softmanager/canonical_json.hpp"
#include "softmanager/client.hpp"
#include "softmanager/crypto.hpp"
#include "softmanager/error.hpp"
#include "softmanager/lease.hpp"

#include <algorithm>
#include <cstring>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>

#ifndef SOFTMANAGER_VECTORS_DIR
#error SOFTMANAGER_VECTORS_DIR required
#endif

namespace {

std::string read_file(const std::string& path) {
  std::ifstream in(path);
  if (!in) throw std::runtime_error("missing " + path);
  std::ostringstream oss;
  oss << in.rdbuf();
  return oss.str();
}

int failures = 0;

void expect(bool cond, const char* msg) {
  if (!cond) {
    std::cerr << "FAIL: " << msg << "\n";
    ++failures;
  } else {
    std::cout << "ok: " << msg << "\n";
  }
}

}  // namespace

int main() {
  using namespace softmanager;
  const std::string vectors = SOFTMANAGER_VECTORS_DIR;
  const std::string pk = "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c";

  {
    auto raw = read_file(vectors + "/signed_lease_ed25519.json");
    SignedLease lease = nlohmann::json::parse(raw).get<SignedLease>();
    verify_lease(lease, pk, 2000, "stable-client-generated-id", "REMOTEDESK");
    auto ents = entitlements_from_lease(lease);
    expect(std::find(ents.features.begin(), ents.features.end(), "feature.remote_access") !=
               ents.features.end(),
           "feature present");
    expect(ents.allowed_channels.size() == 1 && ents.allowed_channels[0] == "stable",
           "channel stable");
  }

  {
    auto raw = read_file(vectors + "/signed_lease_ed25519.json");
    SignedLease lease = nlohmann::json::parse(raw).get<SignedLease>();
    bool threw = false;
    try {
      verify_lease(lease, pk, 9000);
    } catch (const Error& e) {
      threw = e.code() == ErrorCode::LeaseExpired;
    }
    expect(threw, "expired lease rejected");
  }

  {
    nlohmann::json v = {{"b", 1}, {"a", 2}};
    expect(canonical_json(v) == "{\"a\":2,\"b\":1}", "canonical key sort");
  }

  {
    const char* msg = "softmanager-phase15";
    auto hex = sha256_hex(reinterpret_cast<const uint8_t*>(msg), std::strlen(msg));
    verify_artifact_sha256(reinterpret_cast<const uint8_t*>(msg), std::strlen(msg), hex);
    bool threw = false;
    try {
      verify_artifact_sha256(reinterpret_cast<const uint8_t*>(msg), std::strlen(msg), "00");
    } catch (const Error&) {
      threw = true;
    }
    expect(threw, "hash mismatch rejected");
  }

  {
    auto raw = read_file(vectors + "/signed_lease_ed25519.json");
    SignedLease lease = nlohmann::json::parse(raw).get<SignedLease>();
    auto store = std::make_shared<MemoryLeaseStore>();
    store->save(lease);
    SoftmanagerClient client(ClientConfig{"http://127.0.0.1:9", "REMOTEDESK"},
                             DeviceInfo{"stable-client-generated-id", "fp"}, store);
    client.register_public_key("lease-signing-dev-1", pk);
    auto offline = client.validate_offline(2000);
    expect(offline.claims.lease_id == "lease-1", "offline validate");
  }

  if (failures) {
    std::cerr << failures << " failure(s)\n";
    return 1;
  }
  std::cout << "all passed\n";
  return 0;
}
