#pragma once

#include <nlohmann/json.hpp>
#include <string>

namespace softmanager {

/// Deterministic JSON matching Rust crypto_core::canonical_json (sorted object keys).
std::string canonical_json(const nlohmann::json& value);

}  // namespace softmanager
