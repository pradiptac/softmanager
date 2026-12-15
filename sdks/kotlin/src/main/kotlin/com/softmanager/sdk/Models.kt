package com.softmanager.sdk

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class DeviceInfo(
    @SerialName("device_id") val deviceId: String,
    @SerialName("fingerprint_hash") val fingerprintHash: String,
    val name: String? = null,
    val os: String? = null,
    val architecture: String? = null,
)

@Serializable
data class LeaseClaims(
    @SerialName("schema_version") val schemaVersion: String,
    val issuer: String,
    val audience: String,
    @SerialName("lease_id") val leaseId: String,
    @SerialName("license_id") val licenseId: String,
    @SerialName("activation_id") val activationId: String,
    @SerialName("product_code") val productCode: String,
    @SerialName("device_id") val deviceId: String,
    @SerialName("issued_at") val issuedAt: String,
    @SerialName("not_before") val notBefore: String,
    @SerialName("expires_at") val expiresAt: String,
    val features: List<String> = emptyList(),
    @SerialName("updates_until") val updatesUntil: String? = null,
    @SerialName("allowed_channels") val allowedChannels: List<String> = emptyList(),
    @SerialName("signing_key_id") val signingKeyId: String,
)

@Serializable
data class SignedLease(
    val claims: LeaseClaims,
    val signature: String,
    val encoding: String,
)

@Serializable
data class ActivateLicenseResponse(
    @SerialName("activation_id") val activationId: String,
    val lease: SignedLease,
)

@Serializable
data class ValidateLicenseResponse(
    val lease: SignedLease,
)

@Serializable
internal data class ActivateLicenseRequest(
    @SerialName("product_code") val productCode: String,
    @SerialName("license_key") val licenseKey: String,
    val device: DeviceInfo,
    val email: String? = null,
    @SerialName("application_version") val applicationVersion: String? = null,
    @SerialName("sdk_version") val sdkVersion: String? = null,
)

@Serializable
internal data class ValidateLicenseRequest(
    @SerialName("activation_id") val activationId: String,
    @SerialName("lease_id") val leaseId: String? = null,
    @SerialName("sdk_version") val sdkVersion: String? = null,
)

@Serializable
internal data class DeactivateLicenseRequest(
    @SerialName("activation_id") val activationId: String,
    val reason: String? = null,
)

@Serializable
internal data class LeasePublicKey(
    @SerialName("key_id") val keyId: String,
    @SerialName("public_key") val publicKey: String,
    val status: String? = null,
)

@Serializable
internal data class KeysResponse(
    val items: List<LeasePublicKey> = emptyList(),
)
