import Foundation

public struct DeviceInfo: Codable, Sendable {
    public var deviceId: String
    public var fingerprintHash: String
    public var name: String?
    public var os: String?
    public var architecture: String?

    public init(
        deviceId: String,
        fingerprintHash: String,
        name: String? = nil,
        os: String? = nil,
        architecture: String? = nil
    ) {
        self.deviceId = deviceId
        self.fingerprintHash = fingerprintHash
        self.name = name
        self.os = os
        self.architecture = architecture
    }

    enum CodingKeys: String, CodingKey {
        case deviceId = "device_id"
        case fingerprintHash = "fingerprint_hash"
        case name, os, architecture
    }
}

public struct LeaseClaims: Codable, Sendable, Equatable {
    public var schemaVersion: String
    public var issuer: String
    public var audience: String
    public var leaseId: String
    public var licenseId: String
    public var activationId: String
    public var productCode: String
    public var deviceId: String
    public var issuedAt: String
    public var notBefore: String
    public var expiresAt: String
    public var features: [String]
    public var updatesUntil: String?
    public var allowedChannels: [String]
    public var signingKeyId: String

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case issuer, audience
        case leaseId = "lease_id"
        case licenseId = "license_id"
        case activationId = "activation_id"
        case productCode = "product_code"
        case deviceId = "device_id"
        case issuedAt = "issued_at"
        case notBefore = "not_before"
        case expiresAt = "expires_at"
        case features
        case updatesUntil = "updates_until"
        case allowedChannels = "allowed_channels"
        case signingKeyId = "signing_key_id"
    }
}

public struct SignedLease: Codable, Sendable, Equatable {
    public var claims: LeaseClaims
    public var signature: String
    public var encoding: String
}

public struct ActivateLicenseResponse: Codable, Sendable {
    public var activationId: String
    public var lease: SignedLease

    enum CodingKeys: String, CodingKey {
        case activationId = "activation_id"
        case lease
    }
}

public struct ValidateLicenseResponse: Codable, Sendable {
    public var lease: SignedLease
}

public struct LeasePublicKey: Codable, Sendable {
    public var keyId: String
    public var publicKey: String
    public var status: String?

    enum CodingKeys: String, CodingKey {
        case keyId = "key_id"
        case publicKey = "public_key"
        case status
    }
}

struct ActivateLicenseRequest: Encodable {
    var productCode: String
    var licenseKey: String
    var device: DeviceInfo
    var email: String?
    var applicationVersion: String?
    var sdkVersion: String?

    enum CodingKeys: String, CodingKey {
        case productCode = "product_code"
        case licenseKey = "license_key"
        case device, email
        case applicationVersion = "application_version"
        case sdkVersion = "sdk_version"
    }
}

struct ValidateLicenseRequest: Encodable {
    var activationId: String
    var leaseId: String?
    var sdkVersion: String?

    enum CodingKeys: String, CodingKey {
        case activationId = "activation_id"
        case leaseId = "lease_id"
        case sdkVersion = "sdk_version"
    }
}

struct DeactivateLicenseRequest: Encodable {
    var activationId: String
    var reason: String?

    enum CodingKeys: String, CodingKey {
        case activationId = "activation_id"
        case reason
    }
}
