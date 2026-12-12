package io.github.infinifar.wakey.core
import io.github.infinifar.wakey.R

import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.URI
import javax.net.ssl.HttpsURLConnection

sealed interface Route {
    data class Local(val mac: String, val broadcast: String, val port: Int, val host: String = "") : Route
    data class Bridge(
        val origin: String,
        val deviceId: String,
        val tls: StoredTls = StoredTls(),
        val certificateOnly: Boolean = false,
        val needsClient: Boolean = false,
        val needsCa: Boolean = false,
        val powerEnabled: Boolean = false
    ) : Route
}

data class Device(val key: String, val name: String, val route: Route)

private val macPattern = Regex("[0-9a-fA-F]{2}([:-])[0-9a-fA-F]{2}(?:\\1[0-9a-fA-F]{2}){4}")
private val idPattern = Regex("[A-Za-z0-9_-]{1,48}")
val tokenPattern = Regex("[0-9a-fA-F]{64}")

class InputError(val label: Int) : IllegalArgumentException()

private inline fun ensureInput(valid: Boolean, message: () -> Int) {
    if (!valid) throw InputError(message())
}

fun magicPacket(mac: String): ByteArray {
    ensureInput(macPattern.matches(mac)) { R.string.bad_mac }
    val bytes = mac.split(':', '-').map { it.toInt(16).toByte() }
    ensureInput(bytes.any { it.toInt() != 0 } && bytes.first().toInt() and 1 == 0) {
        R.string.bad_mac
    }
    return ByteArray(102) { if (it < 6) 0xff.toByte() else bytes[(it - 6) % 6] }
}

private fun ipv4(value: String): InetAddress {
    val octets = value.split('.').map { it.toIntOrNull() }
    ensureInput(octets.size == 4 && octets.all { it != null && it in 0..255 } &&
        octets.joinToString(".") == value) { R.string.bad_ip }
    val address = InetAddress.getByAddress(octets.map { requireNotNull(it).toByte() }.toByteArray())
    ensureInput(!address.isAnyLocalAddress && !address.isMulticastAddress) { R.string.bad_ip }
    return address
}

fun Route.Bridge.endpoint(): URI {
    ensureInput(idPattern.matches(deviceId)) { R.string.bad_id }
    val uri = runCatching { URI(origin) }.getOrNull()
    if (uri == null) throw InputError(R.string.bad_origin)
    ensureInput(uri.scheme == "https" && uri.host != null &&
        uri.rawUserInfo == null && uri.rawQuery == null && uri.rawFragment == null &&
        uri.rawPath in listOf("", "/") && (uri.port == -1 || uri.port in 1..65535)) {
        R.string.bad_origin
    }
    return uri.resolve("/v1/devices/$deviceId/wake")
}

fun Device.validate(allowIncomplete: Boolean = false) {
    ensureInput(name.isNotBlank() && name.length <= 48) { R.string.bad_name }
    when (route) {
        is Route.Local -> {
            magicPacket(route.mac)
            ipv4(route.broadcast)
            if (route.host.isNotBlank()) {
                ensureInput(!ipv4(route.host).isLoopbackAddress && route.host != "255.255.255.255") { R.string.bad_ip }
            }
            ensureInput(route.port in 1..65535) { R.string.bad_ip }
        }
        is Route.Bridge -> {
            route.endpoint()
            ensureInput(allowIncomplete || (
                (!(route.certificateOnly || route.needsClient) || route.tls.client != null) &&
                    (!route.needsCa || route.tls.ca != null))) { R.string.cert_required }
        }
    }
}

enum class SendResult(val message: Int) {
    SENT(R.string.sent),
    DENIED(R.string.denied),
    PROXY_AUTH(R.string.proxy_hint),
    MISSING(R.string.missing),
    WAIT(R.string.wait_retry),
    ACCEPTED(R.string.power_ok),
    SIMULATED(R.string.dry_run),
    DISABLED(R.string.power_disabled),
    UNCONFIRMED(R.string.power_unknown),
    FAILED(R.string.failed)
}

// Called on Dispatchers.IO. Never forward the token across a redirect.
fun sendWake(device: Device, token: String?, tls: BridgeTls): SendResult = when (val route = device.route) {
    is Route.Local -> {
        val payload = magicPacket(route.mac)
        DatagramSocket().use { socket ->
            socket.broadcast = true
            socket.send(DatagramPacket(payload, payload.size, ipv4(route.broadcast), route.port))
        }
        SendResult.SENT
    }
    is Route.Bridge -> {
        device.validate()
        require(route.certificateOnly || (token != null && tokenPattern.matches(token)))
        val factory = tls.socketFactory(device)
        val connection = route.endpoint().toURL().openConnection() as HttpsURLConnection
        try {
            if (factory != null) connection.sslSocketFactory = factory
            connection.connectTimeout = 5_000
            connection.readTimeout = 5_000
            connection.instanceFollowRedirects = false
            connection.requestMethod = "POST"
            if (!route.certificateOnly) connection.setRequestProperty("Authorization", "Bearer $token")
            when (connection.responseCode) {
                204 -> SendResult.SENT
                401 -> if (route.certificateOnly) SendResult.PROXY_AUTH else SendResult.DENIED
                404 -> SendResult.MISSING
                429 -> SendResult.WAIT
                else -> SendResult.FAILED
            }
        } finally {
            connection.disconnect()
        }
    }
}
