#include "softmanager/canonical_json.hpp"

#include <map>
#include <sstream>

namespace softmanager {
namespace {

void write_canonical(std::ostringstream& out, const nlohmann::json& value) {
  using nlohmann::json;
  switch (value.type()) {
    case json::value_t::null:
      out << "null";
      break;
    case json::value_t::boolean:
      out << (value.get<bool>() ? "true" : "false");
      break;
    case json::value_t::number_integer:
    case json::value_t::number_unsigned:
    case json::value_t::number_float:
      out << value.dump();
      break;
    case json::value_t::string:
      out << json(value.get<std::string>()).dump();
      break;
    case json::value_t::array: {
      out << '[';
      bool first = true;
      for (const auto& item : value) {
        if (!first) out << ',';
        first = false;
        write_canonical(out, item);
      }
      out << ']';
      break;
    }
    case json::value_t::object: {
      std::map<std::string, json> ordered;
      for (auto it = value.begin(); it != value.end(); ++it) ordered.emplace(it.key(), it.value());
      out << '{';
      bool first = true;
      for (const auto& kv : ordered) {
        if (!first) out << ',';
        first = false;
        out << json(kv.first).dump() << ':';
        write_canonical(out, kv.second);
      }
      out << '}';
      break;
    }
    default:
      out << value.dump();
      break;
  }
}

}  // namespace

std::string canonical_json(const nlohmann::json& value) {
  std::ostringstream out;
  write_canonical(out, value);
  return out.str();
}

}  // namespace softmanager
