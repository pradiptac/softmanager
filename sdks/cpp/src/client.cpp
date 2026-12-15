#include "softmanager/client.hpp"

#include "softmanager/error.hpp"
#include "softmanager/lease.hpp"

#include <curl/curl.h>

#include <algorithm>
#include <sstream>

namespace softmanager {
namespace {

size_t write_cb(char* ptr, size_t size, size_t nmemb, void* userdata) {
  auto* out = static_cast<std::string*>(userdata);
  out->append(ptr, size * nmemb);
  return size * nmemb;
}

}  // namespace

SoftmanagerClient::SoftmanagerClient(ClientConfig config, DeviceInfo device,
                                     std::shared_ptr<LeaseStore> store)
    : config_(std::move(config)), device_(std::move(device)), store_(std::move(store)) {
  curl_global_init(CURL_GLOBAL_DEFAULT);
  curl_ = curl_easy_init();
  if (!curl_) throw Error(ErrorCode::Http, "curl_easy_init failed");
}

SoftmanagerClient::~SoftmanagerClient() {
  if (curl_) curl_easy_cleanup(static_cast<CURL*>(curl_));
  curl_global_cleanup();
}

void SoftmanagerClient::register_public_key(const std::string& key_id,
                                            const std::string& public_key_hex) {
  public_keys_[key_id] = public_key_hex;
}

std::string SoftmanagerClient::get_json(const std::string& path) {
  auto* curl = static_cast<CURL*>(curl_);
  std::string url = config_.base_url;
  if (!url.empty() && url.back() == '/') url.pop_back();
  url += path;
  std::string body;
  curl_easy_reset(curl);
  curl_easy_setopt(curl, CURLOPT_URL, url.c_str());
  curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_cb);
  curl_easy_setopt(curl, CURLOPT_WRITEDATA, &body);
  curl_easy_setopt(curl, CURLOPT_TIMEOUT_MS, config_.timeout_ms);
  CURLcode rc = curl_easy_perform(curl);
  if (rc != CURLE_OK) throw Error(ErrorCode::Http, curl_easy_strerror(rc));
  long status = 0;
  curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &status);
  if (status < 200 || status >= 300) throw Error(ErrorCode::Api, body, static_cast<int>(status));
  return body;
}

std::string SoftmanagerClient::post_json(const std::string& path, const nlohmann::json& body) {
  auto* curl = static_cast<CURL*>(curl_);
  std::string url = config_.base_url;
  if (!url.empty() && url.back() == '/') url.pop_back();
  url += path;
  std::string payload = body.dump();
  std::string resp;
  struct curl_slist* headers = nullptr;
  headers = curl_slist_append(headers, "Content-Type: application/json");
  curl_easy_reset(curl);
  curl_easy_setopt(curl, CURLOPT_URL, url.c_str());
  curl_easy_setopt(curl, CURLOPT_HTTPHEADER, headers);
  curl_easy_setopt(curl, CURLOPT_POSTFIELDS, payload.c_str());
  curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, write_cb);
  curl_easy_setopt(curl, CURLOPT_WRITEDATA, &resp);
  curl_easy_setopt(curl, CURLOPT_TIMEOUT_MS, config_.timeout_ms);
  CURLcode rc = curl_easy_perform(curl);
  curl_slist_free_all(headers);
  if (rc != CURLE_OK) throw Error(ErrorCode::Http, curl_easy_strerror(rc));
  long status = 0;
  curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &status);
  if (status < 200 || status >= 300) throw Error(ErrorCode::Api, resp, static_cast<int>(status));
  return resp;
}

void SoftmanagerClient::refresh_public_keys() {
  auto raw = get_json("/api/v1/keys/lease");
  auto j = nlohmann::json::parse(raw);
  public_keys_.clear();
  for (const auto& item : j.at("items")) {
    auto status = item.at("status").get<std::string>();
    if (status == "active" || status == "retired") {
      public_keys_[item.at("key_id").get<std::string>()] =
          item.at("public_key").get<std::string>();
    }
  }
}

ActivateResponse SoftmanagerClient::activate(const std::string& license_key,
                                             const std::string& email) {
  nlohmann::json device = {{"device_id", device_.device_id},
                           {"fingerprint_hash", device_.fingerprint_hash}};
  if (device_.name) device["name"] = *device_.name;
  if (device_.os) device["os"] = *device_.os;
  if (device_.architecture) device["architecture"] = *device_.architecture;

  nlohmann::json body = {{"product_code", config_.product_code},
                         {"license_key", license_key},
                         {"device", device},
                         {"sdk_version", "0.1.0"}};
  if (!email.empty()) body["email"] = email;
  auto raw = post_json("/api/v1/licenses/activate", body);
  auto j = nlohmann::json::parse(raw);
  ActivateResponse out;
  out.activation_id = j.at("activation_id").get<std::string>();
  out.license_id = j.at("license_id").get<std::string>();
  out.product_code = j.at("product_code").get<std::string>();
  out.status = j.at("status").get<std::string>();
  out.server_time = j.at("server_time").get<std::string>();
  j.at("lease").get_to(out.lease);
  store_->save(out.lease);
  return out;
}

SignedLease SoftmanagerClient::validate_offline(int64_t now_ms) {
  auto lease = store_->load();
  if (!lease) throw Error(ErrorCode::OfflineUnavailable, "no cached lease");
  auto it = public_keys_.find(lease->claims.signing_key_id);
  if (it == public_keys_.end())
    throw Error(ErrorCode::Config, "unknown signing key " + lease->claims.signing_key_id);

  int64_t not_before = 0;
  int64_t expires = 0;
  try {
    not_before = std::stoll(lease->claims.not_before);
  } catch (...) {
  }
  try {
    expires = std::stoll(lease->claims.expires_at);
  } catch (...) {
    expires = INT64_MAX;
  }
  constexpr int64_t kSkew = 60000;
  if (now_ms + kSkew < not_before) throw Error(ErrorCode::LeaseNotBefore, "lease not yet valid");
  if (now_ms > expires + config_.offline_grace_ms)
    throw Error(ErrorCode::LeaseExpired, "lease expired");
  const int64_t probe = std::clamp(now_ms, not_before, expires);
  verify_lease(*lease, it->second, probe, device_.device_id, config_.product_code);
  return *lease;
}

UpdateCheckResponse SoftmanagerClient::check_update(const std::string& current_version,
                                                    const std::string& platform,
                                                    const std::string& architecture,
                                                    const std::string& channel,
                                                    const std::string& installed_artifact_hash) {
  auto lease = store_->load();
  if (!lease) throw Error(ErrorCode::OfflineUnavailable, "no cached lease");
  nlohmann::json body = {{"product_code", config_.product_code},
                         {"activation_id", lease->claims.activation_id},
                         {"current_version", current_version},
                         {"platform", platform},
                         {"architecture", architecture},
                         {"channel", channel},
                         {"sdk_version", "0.1.0"}};
  if (!installed_artifact_hash.empty())
    body["installed_artifact_hash"] = installed_artifact_hash;
  auto raw = post_json("/api/v1/updates/check", body);
  auto j = nlohmann::json::parse(raw);
  UpdateCheckResponse out;
  out.update_available = j.at("update_available").get<bool>();
  out.server_time = j.at("server_time").get<std::string>();
  if (j.contains("target_version") && !j["target_version"].is_null())
    out.target_version = j["target_version"].get<std::string>();
  if (j.contains("update_type") && !j["update_type"].is_null())
    out.update_type = j["update_type"].get<std::string>();
  if (j.contains("release_id") && !j["release_id"].is_null())
    out.release_id = j["release_id"].get<std::string>();
  if (j.contains("mandatory") && !j["mandatory"].is_null())
    out.mandatory = j["mandatory"].get<bool>();
  if (j.contains("minimum_supported_version") && !j["minimum_supported_version"].is_null())
    out.minimum_supported_version = j["minimum_supported_version"].get<std::string>();
  return out;
}

void SoftmanagerClient::report_update_result(const std::string& release_id, const std::string& result) {
  auto lease = store_->load();
  if (!lease) throw Error(ErrorCode::OfflineUnavailable, "no cached lease");
  nlohmann::json body = {{"activation_id", lease->claims.activation_id},
                         {"release_id", release_id},
                         {"result", result}};
  post_json("/api/v1/client/update-result", body);
}

}  // namespace softmanager
