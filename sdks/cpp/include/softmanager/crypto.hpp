#pragma once

#include <cstdint>
#include <string>
#include <vector>

namespace softmanager {

std::vector<uint8_t> hex_decode(const std::string& hex);
std::string hex_encode(const uint8_t* data, size_t len);
std::string sha256_hex(const uint8_t* data, size_t len);
bool verify_ed25519(const uint8_t* public_key_32, const uint8_t* message, size_t message_len,
                    const uint8_t* signature_64);
void verify_artifact_sha256(const uint8_t* data, size_t len, const std::string& expected_hex);

}  // namespace softmanager
