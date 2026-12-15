import CryptoKit
import Foundation

public enum SoftmanagerError: Error, Equatable {
    case serialize(String)
    case http(Int, String)
    case leaseSchema
    case leaseIssuer
    case leaseEncoding
    case leaseDevice
    case leaseProduct
    case leaseNotBefore
    case leaseExpired
    case leaseBadSignature
    case leaseUnknownKey
    case missingActivation
}

public enum LeaseVerifier {
    public static let schemaVersion = "1"
    public static let issuer = "softmanager"

    public static func parseInstantMs(_ raw: String) -> Int64? {
        let s = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if s.isEmpty { return nil }
        if let n = Int64(s) { return n }
        let iso = ISO8601DateFormatter()
        iso.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = iso.date(from: s) {
            return Int64(d.timeIntervalSince1970 * 1000)
        }
        iso.formatOptions = [.withInternetDateTime]
        if let d = iso.date(from: s) {
            return Int64(d.timeIntervalSince1970 * 1000)
        }
        return nil
    }

    public static func verify(
        lease: SignedLease,
        publicKeyHex: String,
        nowMs: Int64,
        expectedDeviceId: String? = nil,
        expectedProductCode: String? = nil
    ) throws {
        guard lease.claims.schemaVersion == schemaVersion else { throw SoftmanagerError.leaseSchema }
        guard lease.claims.issuer == issuer else { throw SoftmanagerError.leaseIssuer }
        guard lease.encoding == "ed25519-hex" else { throw SoftmanagerError.leaseEncoding }
        if let expectedDeviceId, !expectedDeviceId.isEmpty, lease.claims.deviceId != expectedDeviceId {
            throw SoftmanagerError.leaseDevice
        }
        if let expectedProductCode, !expectedProductCode.isEmpty {
            if lease.claims.productCode != expectedProductCode || lease.claims.audience != expectedProductCode {
                throw SoftmanagerError.leaseProduct
            }
        }

        let notBefore = parseInstantMs(lease.claims.notBefore) ?? 0
        let expires = parseInstantMs(lease.claims.expiresAt) ?? Int64.max
        if nowMs < notBefore { throw SoftmanagerError.leaseNotBefore }
        if nowMs > expires { throw SoftmanagerError.leaseExpired }

        let message = try CanonicalJSON.data(encoding: lease.claims)
        let pkBytes = try hexDecode(publicKeyHex)
        let sigBytes = try hexDecode(lease.signature)
        guard pkBytes.count == 32 else { throw SoftmanagerError.leaseUnknownKey }
        guard sigBytes.count == 64 else { throw SoftmanagerError.leaseBadSignature }

        let publicKey: Curve25519.Signing.PublicKey
        do {
            publicKey = try Curve25519.Signing.PublicKey(rawRepresentation: pkBytes)
        } catch {
            throw SoftmanagerError.leaseUnknownKey
        }
        guard publicKey.isValidSignature(sigBytes, for: message) else {
            throw SoftmanagerError.leaseBadSignature
        }
    }

    private static func hexDecode(_ hex: String) throws -> Data {
        var s = hex.trimmingCharacters(in: .whitespacesAndNewlines)
        if s.count % 2 != 0 { throw SoftmanagerError.leaseBadSignature }
        var data = Data(capacity: s.count / 2)
        var idx = s.startIndex
        while idx < s.endIndex {
            let next = s.index(idx, offsetBy: 2)
            guard let b = UInt8(s[idx..<next], radix: 16) else {
                throw SoftmanagerError.leaseBadSignature
            }
            data.append(b)
            idx = next
        }
        return data
    }
}
