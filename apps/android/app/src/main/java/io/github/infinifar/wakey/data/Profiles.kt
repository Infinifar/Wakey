package io.github.infinifar.wakey.data

import io.github.infinifar.wakey.core.*
import org.json.JSONObject

internal fun Device.encode(portable: Boolean = false) = JSONObject().apply {
    if (!portable) put("key", key)
    put("name", name)
    when (route) {
        is Route.Local -> {
            put("mac", route.mac)
            put("broadcast", route.broadcast)
            put("port", route.port)
            put("host", route.host)
        }
        is Route.Bridge -> {
            put("origin", route.origin)
            put("id", route.deviceId)
            if (route.powerEnabled) put("powerEnabled", true)
            if (!portable) {
                put("client", route.tls.client)
                put("ca", route.tls.ca)
            }
            put("needsClient", route.needsClient || (portable && route.tls.client != null))
            put("needsCa", route.needsCa || (portable && route.tls.ca != null))
            put("certificateOnly", route.certificateOnly)
        }
    }
}

internal fun JSONObject.decode(importKey: String? = null): Device {
    val route = if (has("origin")) {
        Route.Bridge(
            getString("origin"), getString("id"),
            if (importKey != null) StoredTls() else StoredTls(
                if (has("client")) getString("client") else null,
                if (has("ca")) getString("ca") else null
            ),
            optBoolean("certificateOnly", false),
            optBoolean("needsClient", false),
            optBoolean("needsCa", false),
            optBoolean("powerEnabled", false)
        )
    } else {
        Route.Local(getString("mac"), getString("broadcast"), getInt("port"), optString("host", ""))
    }
    return Device(importKey ?: getString("key"), getString("name"), route).also {
        it.validate(allowIncomplete = true)
    }
}

internal fun Device.group() = (route as? Route.Bridge)?.origin?.removeSuffix("/")?.lowercase()
