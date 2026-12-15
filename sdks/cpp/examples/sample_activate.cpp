#include "softmanager/client.hpp"
#include "softmanager/crypto.hpp"
#include "softmanager/lease.hpp"

#include <chrono>
#include <iostream>

int main(int argc, char** argv) {
  if (argc < 5) {
    std::cerr << "Usage: softmanager_sample_activate <baseUrl> <productCode> <licenseKey> <email>\n";
    return 2;
  }
  using namespace softmanager;
  const std::string base = argv[1];
  const std::string product = argv[2];
  const std::string key = argv[3];
  const std::string email = argv[4];

  DeviceInfo device;
  device.device_id = "cpp-sample-device";
  device.fingerprint_hash = sha256_hex(reinterpret_cast<const uint8_t*>("cpp-sample"), 9);
  device.name = "cpp-sample";

  SoftmanagerClient client(ClientConfig{base, product}, device, std::make_shared<MemoryLeaseStore>());
  client.refresh_public_keys();
  auto act = client.activate(key, email);
  std::cout << "activated " << act.activation_id << " status=" << act.status << "\n";

  const auto now = std::chrono::duration_cast<std::chrono::milliseconds>(
                       std::chrono::system_clock::now().time_since_epoch())
                       .count();
  auto offline = client.validate_offline(now);
  auto ents = entitlements_from_lease(offline);
  std::cout << "offline ok; channels=";
  for (const auto& c : ents.allowed_channels) std::cout << c << " ";
  std::cout << "\n";

  auto check = client.check_update("0.0.1", "windows", "x86_64");
  std::cout << "update_available=" << check.update_available << "\n";
  return 0;
}
