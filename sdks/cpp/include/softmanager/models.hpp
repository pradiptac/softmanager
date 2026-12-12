#pragma once

#include <nlohmann/json.hpp>
#include <optional>
#include <string>
#include <vector>

namespace softmanager {

struct DeviceInfo {
  std::string device_id;
  std::string fingerprint_hash;
  std::optional<std::string> name;
  std::optional<std::string> os;
  std::optional<std::string> architecture;
};

struct LeaseClaims {
  std::string schema_version;
  std::string issuer;
  std::string audience;
  std::string lease_id;
  std::string license_id;
  std::string activation_id;
  std::string product_code;
  std::string device_id;
  std::string issued_at;
  std::string not_before;
  std::string expires_at;
  std::vector<std::string> features;
  std::optional<std::string> updates_until;
  std::vector<std::string> allowed_channels;
  std::string signing_key_id;
};

struct SignedLease {
  LeaseClaims claims;
  std::string signature;
  std::string encoding;
};

struct EntitlementView {
  std::vector<std::string> features;
  std::optional<std::string> updates_until;
  std::vector<std::string> allowed_channels;
};

inline void to_json(nlohmann::json& j, const LeaseClaims& c) {
  j = nlohmann::json{{"schema_version", c.schema_version},
                     {"issuer", c.issuer},
                     {"audience", c.audience},
                     {"lease_id", c.lease_id},
                     {"license_id", c.license_id},
                     {"activation_id", c.activation_id},
                     {"product_code", c.product_code},
                     {"device_id", c.device_id},
                     {"issued_at", c.issued_at},
                     {"not_before", c.not_before},
                     {"expires_at", c.expires_at},
                     {"features", c.features},
                     {"allowed_channels", c.allowed_channels},
                     {"signing_key_id", c.signing_key_id}};
  if (c.updates_until) j["updates_until"] = *c.updates_until;
}

inline void from_json(const nlohmann::json& j, LeaseClaims& c) {
  j.at("schema_version").get_to(c.schema_version);
  j.at("issuer").get_to(c.issuer);
  j.at("audience").get_to(c.audience);
  j.at("lease_id").get_to(c.lease_id);
  j.at("license_id").get_to(c.license_id);
  j.at("activation_id").get_to(c.activation_id);
  j.at("product_code").get_to(c.product_code);
  j.at("device_id").get_to(c.device_id);
  j.at("issued_at").get_to(c.issued_at);
  j.at("not_before").get_to(c.not_before);
  j.at("expires_at").get_to(c.expires_at);
  j.at("features").get_to(c.features);
  if (j.contains("updates_until") && !j.at("updates_until").is_null())
    c.updates_until = j.at("updates_until").get<std::string>();
  if (j.contains("allowed_channels")) j.at("allowed_channels").get_to(c.allowed_channels);
  j.at("signing_key_id").get_to(c.signing_key_id);
}

inline void to_json(nlohmann::json& j, const SignedLease& l) {
  j = nlohmann::json{{"claims", l.claims}, {"signature", l.signature}, {"encoding", l.encoding}};
}

inline void from_json(const nlohmann::json& j, SignedLease& l) {
  j.at("claims").get_to(l.claims);
  j.at("signature").get_to(l.signature);
  j.at("encoding").get_to(l.encoding);
}

}  // namespace softmanager
