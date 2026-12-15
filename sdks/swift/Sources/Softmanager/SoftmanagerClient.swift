import Foundation

public struct SoftmanagerConfig: Sendable {
    public var baseURL: URL
    public var productCode: String
    public var sdkVersion: String

    public init(baseURL: URL, productCode: String, sdkVersion: String = "swift-0.1.0") {
        self.baseURL = baseURL
        self.productCode = productCode
        self.sdkVersion = sdkVersion
    }
}

/// Thin licensing client for iOS / macOS. Softmanager updates are desktop-only — use App Store for binaries.
public final class SoftmanagerClient: @unchecked Sendable {
    public let config: SoftmanagerConfig
    public let device: DeviceInfo
    private let session: URLSession
    private var publicKeys: [String: String] = [:]
    private var cachedLease: SignedLease?

    public init(config: SoftmanagerConfig, device: DeviceInfo, session: URLSession = .shared) {
        self.config = config
        self.device = device
        self.session = session
    }

    public var activationId: String? { cachedLease?.claims.activationId }
    public var lease: SignedLease? { cachedLease }

    public func refreshPublicKeys() async throws {
        let url = config.baseURL.appendingPathComponent("api/v1/keys/lease")
        let (data, response) = try await session.data(from: url)
        try Self.throwIfNeeded(response, data: data)
        struct KeysOut: Decodable {
            var items: [LeasePublicKey]
        }
        let decoded = try JSONDecoder().decode(KeysOut.self, from: data)
        var map: [String: String] = [:]
        for k in decoded.items {
            let status = k.status ?? "active"
            if status == "active" || status == "retired" {
                map[k.keyId] = k.publicKey
            }
        }
        publicKeys = map
    }

    @discardableResult
    public func activate(licenseKey: String, email: String) async throws -> ActivateLicenseResponse {
        let body = ActivateLicenseRequest(
            productCode: config.productCode,
            licenseKey: licenseKey,
            device: device,
            email: email,
            applicationVersion: nil,
            sdkVersion: config.sdkVersion
        )
        let out: ActivateLicenseResponse = try await post(
            path: "api/v1/licenses/activate",
            body: body
        )
        cachedLease = out.lease
        return out
    }

    @discardableResult
    public func validateOnline() async throws -> ValidateLicenseResponse {
        guard let lease = cachedLease else { throw SoftmanagerError.missingActivation }
        let body = ValidateLicenseRequest(
            activationId: lease.claims.activationId,
            leaseId: lease.claims.leaseId,
            sdkVersion: config.sdkVersion
        )
        let out: ValidateLicenseResponse = try await post(
            path: "api/v1/licenses/validate",
            body: body
        )
        cachedLease = out.lease
        return out
    }

    public func deactivate(reason: String? = nil) async throws {
        guard let lease = cachedLease else { throw SoftmanagerError.missingActivation }
        let body = DeactivateLicenseRequest(activationId: lease.claims.activationId, reason: reason)
        struct DeactivateOut: Decodable { var status: String? }
        let _: DeactivateOut = try await post(path: "api/v1/licenses/deactivate", body: body)
        cachedLease = nil
    }

    public func validateOffline(nowMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) throws -> SignedLease {
        guard let lease = cachedLease else { throw SoftmanagerError.missingActivation }
        guard let pk = publicKeys[lease.claims.signingKeyId] else {
            throw SoftmanagerError.leaseUnknownKey
        }
        try LeaseVerifier.verify(
            lease: lease,
            publicKeyHex: pk,
            nowMs: nowMs,
            expectedDeviceId: device.deviceId,
            expectedProductCode: config.productCode
        )
        return lease
    }

    public func restoreLease(_ lease: SignedLease) {
        cachedLease = lease
    }

    private func post<Body: Encodable, Out: Decodable>(path: String, body: Body) async throws -> Out {
        var url = config.baseURL
        for part in path.split(separator: "/") {
            url.appendPathComponent(String(part))
        }
        var req = URLRequest(url: url)
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.httpBody = try JSONEncoder().encode(body)
        let (data, response) = try await session.data(for: req)
        try Self.throwIfNeeded(response, data: data)
        return try JSONDecoder().decode(Out.self, from: data)
    }

    private static func throwIfNeeded(_ response: URLResponse, data: Data) throws {
        guard let http = response as? HTTPURLResponse else { return }
        guard (200..<300).contains(http.statusCode) else {
            let text = String(data: data, encoding: .utf8) ?? ""
            throw SoftmanagerError.http(http.statusCode, text)
        }
    }
}
