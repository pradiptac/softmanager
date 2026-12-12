#pragma once

#include <stdexcept>
#include <string>

namespace softmanager {

enum class ErrorCode {
  Config,
  Http,
  Api,
  OfflineUnavailable,
  LeaseSchema,
  LeaseUnknownKey,
  LeaseEncoding,
  LeaseBadSignature,
  LeaseNotBefore,
  LeaseExpired,
  LeaseWrongDevice,
  LeaseWrongProduct,
  LeaseWrongIssuer,
  Serialize,
  HashMismatch,
};

class Error : public std::runtime_error {
 public:
  Error(ErrorCode code, std::string message, int status = 0)
      : std::runtime_error(std::move(message)), code_(code), status_(status) {}

  ErrorCode code() const noexcept { return code_; }
  int status() const noexcept { return status_; }

 private:
  ErrorCode code_;
  int status_;
};

}  // namespace softmanager
