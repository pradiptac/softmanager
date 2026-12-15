import Foundation

enum CanonicalJSON {
    /// Deterministic JSON matching crypto_core::canonical_json (sorted object keys, no whitespace).
    static func data(from value: Any) throws -> Data {
        var out = Data()
        try write(&out, value)
        return out
    }

    static func data<T: Encodable>(encoding value: T) throws -> Data {
        let encoder = JSONEncoder()
        // Intermediate JSONSerialization tree so we can re-serialize canonically.
        let raw = try encoder.encode(value)
        let obj = try JSONSerialization.jsonObject(with: raw, options: [.fragmentsAllowed])
        return try data(from: obj)
    }

    private static func write(_ out: inout Data, _ value: Any) throws {
        switch value {
        case is NSNull:
            out.append(contentsOf: Data("null".utf8))
        case let b as Bool:
            out.append(contentsOf: Data((b ? "true" : "false").utf8))
        case let n as NSNumber:
            // Distinguish Bool boxed as NSNumber
            if CFGetTypeID(n) == CFBooleanGetTypeID() {
                out.append(contentsOf: Data((n.boolValue ? "true" : "false").utf8))
            } else {
                out.append(contentsOf: Data(n.stringValue.utf8))
            }
        case let s as String:
            let enc = try JSONSerialization.data(withJSONObject: s, options: [.fragmentsAllowed])
            out.append(enc)
        case let arr as [Any]:
            out.append(UInt8(ascii: "["))
            for (i, item) in arr.enumerated() {
                if i > 0 { out.append(UInt8(ascii: ",")) }
                try write(&out, item)
            }
            out.append(UInt8(ascii: "]"))
        case let dict as [String: Any]:
            let keys = dict.keys.sorted()
            out.append(UInt8(ascii: "{"))
            for (i, k) in keys.enumerated() {
                if i > 0 { out.append(UInt8(ascii: ",")) }
                let keyData = try JSONSerialization.data(withJSONObject: k, options: [.fragmentsAllowed])
                out.append(keyData)
                out.append(UInt8(ascii: ":"))
                try write(&out, dict[k]!)
            }
            out.append(UInt8(ascii: "}"))
        default:
            throw SoftmanagerError.serialize("unsupported JSON value \(type(of: value))")
        }
    }
}
