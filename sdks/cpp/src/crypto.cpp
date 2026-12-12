#include "softmanager/crypto.hpp"

#include "softmanager/error.hpp"

#include <openssl/evp.h>
#include <openssl/sha.h>

#include <cstdio>
#include <iomanip>
#include <sstream>

namespace softmanager {

std::vector<uint8_t> hex_decode(const std::string& hex) {
  if (hex.size() % 2 != 0) throw Error(ErrorCode::LeaseEncoding, "odd hex length");
  std::vector<uint8_t> out(hex.size() / 2);
  for (size_t i = 0; i < out.size(); ++i) {
    unsigned int byte = 0;
    if (sscanf(hex.c_str() + (i * 2), "%2x", &byte) != 1)
      throw Error(ErrorCode::LeaseEncoding, "invalid hex");
    out[i] = static_cast<uint8_t>(byte);
  }
  return out;
}

std::string hex_encode(const uint8_t* data, size_t len) {
  std::ostringstream oss;
  oss << std::hex << std::setfill('0');
  for (size_t i = 0; i < len; ++i) oss << std::setw(2) << static_cast<int>(data[i]);
  return oss.str();
}

std::string sha256_hex(const uint8_t* data, size_t len) {
  uint8_t dig[SHA256_DIGEST_LENGTH];
  SHA256(data, len, dig);
  return hex_encode(dig, SHA256_DIGEST_LENGTH);
}

bool verify_ed25519(const uint8_t* public_key_32, const uint8_t* message, size_t message_len,
                    const uint8_t* signature_64) {
  EVP_PKEY* pkey =
      EVP_PKEY_new_raw_public_key(EVP_PKEY_ED25519, nullptr, public_key_32, 32);
  if (!pkey) return false;
  EVP_MD_CTX* ctx = EVP_MD_CTX_new();
  if (!ctx) {
    EVP_PKEY_free(pkey);
    return false;
  }
  bool ok = EVP_DigestVerifyInit(ctx, nullptr, nullptr, nullptr, pkey) == 1 &&
            EVP_DigestVerify(ctx, signature_64, 64, message, message_len) == 1;
  EVP_MD_CTX_free(ctx);
  EVP_PKEY_free(pkey);
  return ok;
}

void verify_artifact_sha256(const uint8_t* data, size_t len, const std::string& expected_hex) {
  auto got = sha256_hex(data, len);
  if (got.size() != expected_hex.size())
    throw Error(ErrorCode::HashMismatch, "artifact sha256 mismatch");
  for (size_t i = 0; i < got.size(); ++i) {
    char a = got[i];
    char b = expected_hex[i];
    if (a >= 'A' && a <= 'F') a = static_cast<char>(a - 'A' + 'a');
    if (b >= 'A' && b <= 'F') b = static_cast<char>(b - 'A' + 'a');
    if (a != b) throw Error(ErrorCode::HashMismatch, "artifact sha256 mismatch");
  }
}

}  // namespace softmanager
