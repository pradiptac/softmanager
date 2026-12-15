package com.softmanager.sdk

import java.nio.file.Files
import java.nio.file.Path
import kotlin.test.Test
import kotlin.test.assertFailsWith
import kotlinx.serialization.json.Json

class LeaseVerifierTest {
    /** crypto_core::KeyPair::from_seed([0x01; 32]).public_key_hex() */
    private val devPublicKeyHex =
        "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c"

    private val json = Json { ignoreUnknownKeys = true }

    private fun loadLease(): SignedLease {
        val candidates = listOf(
            Path.of("../shared-test-vectors/signed_lease_ed25519.json"),
            Path.of("sdks/shared-test-vectors/signed_lease_ed25519.json"),
            Path.of("../../shared-test-vectors/signed_lease_ed25519.json"),
        )
        val path = candidates.firstOrNull { Files.exists(it) }
            ?: error("signed_lease_ed25519.json not found")
        return json.decodeFromString(Files.readString(path))
    }

    @Test
    fun signedLeaseVector() {
        val lease = loadLease()
        LeaseVerifier.verify(
            lease = lease,
            publicKeyHex = devPublicKeyHex,
            nowMs = 2000,
            expectedDeviceId = "stable-client-generated-id",
            expectedProductCode = "REMOTEDESK",
        )
    }

    @Test
    fun expiredLeaseRejected() {
        val lease = loadLease()
        assertFailsWith<SoftmanagerException.LeaseExpired> {
            LeaseVerifier.verify(lease, devPublicKeyHex, nowMs = 9000)
        }
    }
}
