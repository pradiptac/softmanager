import XCTest
@testable import Softmanager

final class LeaseVerifierTests: XCTestCase {
    /// crypto_core::KeyPair::from_seed([0x01; 32]).public_key_hex()
    private let devPublicKeyHex =
        "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c"

    func testSignedLeaseVector() throws {
        let url = Bundle.module.url(forResource: "signed_lease_ed25519", withExtension: "json")!
        let data = try Data(contentsOf: url)
        let lease = try JSONDecoder().decode(SignedLease.self, from: data)
        try LeaseVerifier.verify(
            lease: lease,
            publicKeyHex: devPublicKeyHex,
            nowMs: 2000,
            expectedDeviceId: "stable-client-generated-id",
            expectedProductCode: "REMOTEDESK"
        )
    }

    func testExpiredLeaseRejected() throws {
        let url = Bundle.module.url(forResource: "signed_lease_ed25519", withExtension: "json")!
        let data = try Data(contentsOf: url)
        let lease = try JSONDecoder().decode(SignedLease.self, from: data)
        XCTAssertThrowsError(
            try LeaseVerifier.verify(lease: lease, publicKeyHex: devPublicKeyHex, nowMs: 9000)
        ) { err in
            XCTAssertEqual(err as? SoftmanagerError, .leaseExpired)
        }
    }
}
