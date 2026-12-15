package com.softmanager.sdk

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.encodeToJsonElement

/** Deterministic JSON matching crypto_core::canonical_json. */
object CanonicalJson {
    private val json = Json { encodeDefaults = false }

    fun encode(element: JsonElement): String {
        val sb = StringBuilder()
        write(sb, element)
        return sb.toString()
    }

    fun encodeClaims(claims: LeaseClaims): ByteArray =
        encode(json.encodeToJsonElement(claims)).toByteArray(Charsets.UTF_8)

    private fun write(sb: StringBuilder, element: JsonElement) {
        when (element) {
            JsonNull -> sb.append("null")
            is JsonPrimitive -> {
                if (element.isString) {
                    sb.append(Json.encodeToString(JsonPrimitive.serializer(), element))
                } else {
                    sb.append(element.content)
                }
            }
            is JsonArray -> {
                sb.append('[')
                element.forEachIndexed { i, item ->
                    if (i > 0) sb.append(',')
                    write(sb, item)
                }
                sb.append(']')
            }
            is JsonObject -> {
                val keys = element.keys.sorted()
                sb.append('{')
                keys.forEachIndexed { i, key ->
                    if (i > 0) sb.append(',')
                    sb.append(Json.encodeToString(JsonPrimitive.serializer(), JsonPrimitive(key)))
                    sb.append(':')
                    write(sb, element.getValue(key))
                }
                sb.append('}')
            }
        }
    }
}
