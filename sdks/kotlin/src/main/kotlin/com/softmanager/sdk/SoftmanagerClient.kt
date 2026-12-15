package com.softmanager.sdk

import java.net.HttpURLConnection
import java.net.URI
import java.nio.charset.StandardCharsets
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

data class SoftmanagerConfig(
    val baseUrl: String,
    val productCode: String,
    val sdkVersion: String = "kotlin-0.1.0",
)

/**
 * Thin licensing client for Android / JVM.
 * Softmanager updates are desktop-only — distribute binaries via Play Store / your MDM.
 */
class SoftmanagerClient(
    private val config: SoftmanagerConfig,
    private val device: DeviceInfo,
) {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = false
    }

    private val publicKeys = mutableMapOf<String, String>()
    var lease: SignedLease? = null
        private set

    val activationId: String? get() = lease?.claims?.activationId

    fun refreshPublicKeys() {
        val body = get("api/v1/keys/lease")
        val decoded = json.decodeFromString<KeysResponse>(body)
        publicKeys.clear()
        for (item in decoded.items) {
            if (item.status == null || item.status == "active" || item.status == "retired") {
                publicKeys[item.keyId] = item.publicKey
            }
        }
    }

    fun activate(licenseKey: String, email: String): ActivateLicenseResponse {
        val req = ActivateLicenseRequest(
            productCode = config.productCode,
            licenseKey = licenseKey,
            device = device,
            email = email.trim().lowercase(),
            sdkVersion = config.sdkVersion,
        )
        val out = post<ActivateLicenseResponse>("api/v1/licenses/activate", json.encodeToString(req))
        lease = out.lease
        return out
    }

    fun validateOnline(): ValidateLicenseResponse {
        val current = lease ?: throw SoftmanagerException.MissingActivation()
        val req = ValidateLicenseRequest(
            activationId = current.claims.activationId,
            leaseId = current.claims.leaseId,
            sdkVersion = config.sdkVersion,
        )
        val out = post<ValidateLicenseResponse>("api/v1/licenses/validate", json.encodeToString(req))
        lease = out.lease
        return out
    }

    fun deactivate(reason: String? = null) {
        val current = lease ?: throw SoftmanagerException.MissingActivation()
        val req = DeactivateLicenseRequest(activationId = current.claims.activationId, reason = reason)
        postRaw("api/v1/licenses/deactivate", json.encodeToString(req))
        lease = null
    }

    fun validateOffline(nowMs: Long = System.currentTimeMillis()): SignedLease {
        val current = lease ?: throw SoftmanagerException.MissingActivation()
        val pk = publicKeys[current.claims.signingKeyId]
            ?: throw SoftmanagerException.LeaseUnknownKey()
        LeaseVerifier.verify(
            lease = current,
            publicKeyHex = pk,
            nowMs = nowMs,
            expectedDeviceId = device.deviceId,
            expectedProductCode = config.productCode,
        )
        return current
    }

    fun restoreLease(signed: SignedLease) {
        lease = signed
    }

    private inline fun <reified T> post(path: String, body: String): T =
        json.decodeFromString(postRaw(path, body))

    private fun postRaw(path: String, body: String): String {
        val url = URI.create(config.baseUrl.trimEnd('/') + "/" + path.trimStart('/')).toURL()
        val conn = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            doOutput = true
            setRequestProperty("Content-Type", "application/json")
            connectTimeout = 30_000
            readTimeout = 60_000
        }
        conn.outputStream.use { it.write(body.toByteArray(StandardCharsets.UTF_8)) }
        return readResponse(conn)
    }

    private fun get(path: String): String {
        val url = URI.create(config.baseUrl.trimEnd('/') + "/" + path.trimStart('/')).toURL()
        val conn = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 30_000
            readTimeout = 60_000
        }
        return readResponse(conn)
    }

    private fun readResponse(conn: HttpURLConnection): String {
        val code = conn.responseCode
        val stream = if (code in 200..299) conn.inputStream else conn.errorStream
        val text = stream?.bufferedReader(StandardCharsets.UTF_8)?.use { it.readText() }.orEmpty()
        if (code !in 200..299) throw SoftmanagerException.Http(code, text)
        return text
    }
}
