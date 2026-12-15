#pragma once

#include "softmanager/models.hpp"

#include <cstdint>
#include <map>
#include <memory>
#include <optional>
#include <string>

namespace softmanager {

class LeaseStore {
 public:
  virtual ~LeaseStore() = default;
  virtual std::optional<SignedLease> load() = 0;
  virtual void save(const SignedLease& lease) = 0;
  virtual void clear() = 0;
};

class MemoryLeaseStore : public LeaseStore {
 public:
  std::optional<SignedLease> load() override { return lease_; }
  void save(const SignedLease& lease) override { lease_ = lease; }
  void clear() override { lease_.reset(); }

 private:
  std::optional<SignedLease> lease_;
};

struct ClientConfig {
  std::string base_url;
  std::string product_code;
  long timeout_ms = 15000;
  int64_t offline_grace_ms = 0;
};

struct ActivateResponse {
  std::string activation_id;
  std::string license_id;
  std::string product_code;
  std::string status;
  SignedLease lease;
  std::string server_time;
};

struct UpdateCheckResponse {
  bool update_available = false;
  std::optional<std::string> target_version;
  std::optional<std::string> update_type;
  std::optional<std::string> release_id;
  std::optional<bool> mandatory;
  std::optional<std::string> minimum_supported_version;
  std::string server_time;
};

class SoftmanagerClient {
 public:
  SoftmanagerClient(ClientConfig config, DeviceInfo device, std::shared_ptr<LeaseStore> store);
  ~SoftmanagerClient();

  SoftmanagerClient(const SoftmanagerClient&) = delete;
  SoftmanagerClient& operator=(const SoftmanagerClient&) = delete;

  void register_public_key(const std::string& key_id, const std::string& public_key_hex);
  void refresh_public_keys();
  ActivateResponse activate(const std::string& license_key, const std::string& email);
  SignedLease validate_offline(int64_t now_ms);
  UpdateCheckResponse check_update(const std::string& current_version, const std::string& platform,
                                   const std::string& architecture,
                                   const std::string& channel = "stable",
                                   const std::string& installed_artifact_hash = "");
  void report_update_result(const std::string& release_id, const std::string& result);

 private:
  std::string post_json(const std::string& path, const nlohmann::json& body);
  std::string get_json(const std::string& path);

  ClientConfig config_;
  DeviceInfo device_;
  std::shared_ptr<LeaseStore> store_;
  std::map<std::string, std::string> public_keys_;
  void* curl_ = nullptr;  // CURL*
};

}  // namespace softmanager
