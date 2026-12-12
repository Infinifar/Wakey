package io.github.infinifar.wakey.core

import java.net.InetAddress
import javax.net.ssl.HttpsURLConnection

// A successful bridge health check says nothing about the target PC.
fun reachable(device: Device, tls: BridgeTls): Boolean = when (val route = device.route) {
    is Route.Local -> route.host.isNotEmpty() && InetAddress.getByName(route.host).isReachable(1800)
    is Route.Bridge -> {
        val conn = route.endpoint().resolve("/healthz").toURL().openConnection() as HttpsURLConnection
        try {
            conn.instanceFollowRedirects = false
            conn.connectTimeout = 4000
            conn.readTimeout = 4000
            tls.socketFactory(device)?.let { conn.sslSocketFactory = it }
            conn.responseCode == 200
        } finally {
            conn.disconnect()
        }
    }
}

// Resolve public DNS off the main thread. Local names need permission before resolution.
fun Route.needsLan(): Boolean {
    if (this is Route.Local) return true
    val host = (this as Route.Bridge).endpoint().host.lowercase().trimEnd('.')
    if ((!host.contains('.') && !host.contains(':')) ||
        listOf(".local", ".lan", ".home.arpa").any { host.endsWith(it) }) return true
    return runCatching { InetAddress.getAllByName(host).any {
        it.isSiteLocalAddress || it.isLinkLocalAddress || it.isMulticastAddress ||
            (it.address.size == 16 && it.address[0].toInt() and 254 == 252)
    } }.getOrDefault(false)
}
