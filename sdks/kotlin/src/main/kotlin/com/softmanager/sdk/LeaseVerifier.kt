package com.softmanager.sdk

import java.security.KeyFactory
import java.security.Signature
import java.security.spec.X509EncodedKeySpec
import java.time.Instant
import java.util.HexFormat

sealed class SoftmanagerException(message: String) : Exception(message) {
    class Serialize(message: String) : SoftmanagerException(message)
    class Http(val status: Int, body: String) : SoftmanagerException("HTTP $status: $body")
    class LeaseSchema : SoftmanagerException("unsupported schema version")
    class LeaseIssuer : SoftmanagerException("issuer mismatch")
    class LeaseEncoding : SoftmanagerException("unsupported encoding")
    class LeaseDevice : SoftmanagerException("device mismatch")
    class LeaseProduct : SoftmanagerException("product mismatch")
    class LeaseNotBefore : SoftmanagerException("lease not yet valid")
    class LeaseExpired : SoftmanagerException("lease expired")
    class LeaseBadSignature : SoftmanagerException("signature verification failed")
    class LeaseUnknownKey : SoftmanagerException("unknown or invalid public key")
    class MissingActivation : SoftmanagerException("no cached lease")
}

object LeaseVerifier {
    const val SCHEMA_VERSION = "1"
    const val ISSUER = "softmanager"

    /** ASN.1 SubjectPublicKeyInfo prefix for a 32-byte raw Ed25519 public key. */
    private val ED25519_SPKI_PREFIX =
        HexFormat.of().parseHex("302a300506032b6570032100")

    fun parseInstantMs(raw: String): Long? {
        val s = raw.trim()
        if (s.isEmpty()) return null
        s.toLongOrNull()?.let { return it }
        return runCatching { Instant.parse(s).toEpochMilli() }.getOrNull()
    }

    fun verify(
        lease: SignedLease,
        publicKeyHex: String,
        nowMs: Long,
        expectedDeviceId: String? = null,
        expectedProductCode: String? = null,
    ) {
        if (lease.claims.schemaVersion != SCHEMA_VERSION) throw SoftmanagerException.LeaseSchema()
        if (lease.claims.issuer != ISSUER) throw SoftmanagerException.LeaseIssuer()
        if (lease.encoding != "ed25519-hex") throw SoftmanagerException.LeaseEncoding()
        if (!expectedDeviceId.isNullOrEmpty() && lease.claims.deviceId != expectedDeviceId) {
            throw SoftmanagerException.LeaseDevice()
        }
        if (!expectedProductCode.isNullOrEmpty()) {
            if (lease.claims.productCode != expectedProductCode ||
                lease.claims.audience != expectedProductCode
            ) {
                throw SoftmanagerException.LeaseProduct()
            }
        }

        val notBefore = parseInstantMs(lease.claims.notBefore) ?: 0L
        val expires = parseInstantMs(lease.claims.expiresAt) ?: Long.MAX_VALUE
        if (nowMs < notBefore) throw SoftmanagerException.LeaseNotBefore()
        if (nowMs > expires) throw SoftmanagerException.LeaseExpired()

        val message = CanonicalJson.encodeClaims(lease.claims)
        val pk = hexDecode(publicKeyHex)
        val sig = hexDecode(lease.signature)
        if (pk.size != 32) throw SoftmanagerException.LeaseUnknownKey()
        if (sig.size != 64) throw SoftmanagerException.LeaseBadSignature()

        if (!verifyEd25519(pk, message, sig)) {
            throw SoftmanagerException.LeaseBadSignature()
        }
    }

    private fun hexDecode(hex: String): ByteArray =
        HexFormat.of().parseHex(hex.trim())

    /** JDK 15+ / Android 13+ Ed25519 via X.509 SPKI wrapping of the raw 32-byte key. */
    private fun verifyEd25519(publicKey: ByteArray, message: ByteArray, signature: ByteArray): Boolean {
        return try {
            val x509 = ED25519_SPKI_PREFIX + publicKey
            val key = KeyFactory.getInstance("Ed25519").generatePublic(X509EncodedKeySpec(x509))
            val verifier = Signature.getInstance("Ed25519")
            verifier.initVerify(key)
            verifier.update(message)
            verifier.verify(signature)
        } catch (_: Exception) {
            false
        }
    }
}
