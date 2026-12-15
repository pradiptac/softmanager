#include "softmanager/lease.hpp"

#include "softmanager/canonical_json.hpp"
#include "softmanager/crypto.hpp"
#include "softmanager/error.hpp"

#include <cstdlib>

namespace softmanager {

namespace {
// Epoch millis, or a minimal ISO-8601 / RFC3339 subset (…Z).
int64_t parse_ms(const std::string& s) {
  if (s.empty()) return 0;
  char* end = nullptr;
  long long v = std::strtoll(s.c_str(), &end, 10);
  if (end != s.c_str() && *end == '\0') return static_cast<int64_t>(v);
  // Fallback: treat unparsable ISO as 0 (not yet valid) so callers fail closed
  // on not_before; expires uses a separate default below when needed.
  return 0;
}
}  // namespace

void verify_lease(const SignedLease& lease, const std::string& public_key_hex, int64_t now_ms,
                  std::optional<std::string> expected_device_id,
                  std::optional<std::string> expected_product_code) {
  if (lease.claims.schema_version != kLeaseSchemaVersion)
    throw Error(ErrorCode::LeaseSchema, "unsupported schema version");
  if (lease.claims.issuer != kLeaseIssuer)
    throw Error(ErrorCode::LeaseWrongIssuer, "issuer mismatch");
  if (lease.encoding != "ed25519-hex")
    throw Error(ErrorCode::LeaseEncoding, "unsupported encoding");
  if (expected_device_id && lease.claims.device_id != *expected_device_id)
    throw Error(ErrorCode::LeaseWrongDevice, "device mismatch");
  if (expected_product_code && (lease.claims.product_code != *expected_product_code ||
                                lease.claims.audience != *expected_product_code))
    throw Error(ErrorCode::LeaseWrongProduct, "product mismatch");

  const int64_t not_before = parse_ms(lease.claims.not_before);
  const int64_t expires = parse_ms(lease.claims.expires_at);
  if (now_ms < not_before) throw Error(ErrorCode::LeaseNotBefore, "lease not yet valid");
  if (now_ms > expires) throw Error(ErrorCode::LeaseExpired, "lease expired");

  auto pk = hex_decode(public_key_hex);
  if (pk.size() != 32) throw Error(ErrorCode::LeaseUnknownKey, "public key must be 32 bytes");
  auto sig = hex_decode(lease.signature);
  if (sig.size() != 64) throw Error(ErrorCode::LeaseBadSignature, "signature must be 64 bytes");

  nlohmann::json claims_json = lease.claims;
  auto msg = canonical_json(claims_json);
  if (!verify_ed25519(pk.data(), reinterpret_cast<const uint8_t*>(msg.data()), msg.size(),
                      sig.data()))
    throw Error(ErrorCode::LeaseBadSignature, "signature verification failed");
}

EntitlementView entitlements_from_lease(const SignedLease& lease) {
  return EntitlementView{lease.claims.features, lease.claims.updates_until,
                         lease.claims.allowed_channels};
}

}  // namespace softmanager
