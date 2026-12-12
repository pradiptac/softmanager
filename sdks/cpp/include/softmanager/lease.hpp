#pragma once

#include "softmanager/models.hpp"

#include <cstdint>
#include <optional>
#include <string>

namespace softmanager {

constexpr const char* kLeaseSchemaVersion = "1";
constexpr const char* kLeaseIssuer = "softmanager";

void verify_lease(const SignedLease& lease, const std::string& public_key_hex, int64_t now_ms,
                  std::optional<std::string> expected_device_id = std::nullopt,
                  std::optional<std::string> expected_product_code = std::nullopt);

EntitlementView entitlements_from_lease(const SignedLease& lease);

}  // namespace softmanager
