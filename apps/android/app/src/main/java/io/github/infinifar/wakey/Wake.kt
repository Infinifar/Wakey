package io.github.infinifar.wakey

import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.URI
import javax.net.ssl.HttpsURLConnection

sealed interface Route {
    data class Local(val mac: String, val broadcast: String, val port: Int) : Route
    data class Bridge(
        val origin: String,
        val deviceId: String,
        val tls: StoredTls = StoredTls(),
        val certificateOnly: Boolean = false
    ) : Route
}

data class Device(val key: String, val name: String, val route: Route)

private val macPattern = Regex("[0-9a-fA-F]{2}([:-])[0-9a-fA-F]{2}(?:\\1[0-9a-fA-F]{2}){4}")
private val idPattern = Regex("[A-Za-z0-9_-]{1,48}")
val tokenPattern = Regex("[0-9a-fA-F]{64}")

fun magicPacket(mac: String): ByteArray {
    require(macPattern.matches(mac)) { "请输入完整的 MAC 地址" }
    val bytes = mac.split(':', '-').map { it.toInt(16).toByte() }
    require(bytes.any { it.toInt() != 0 } && bytes.first().toInt() and 1 == 0) {
        "请使用目标网卡的单播 MAC 地址"
    }
    return ByteArray(102) { if (it < 6) 0xff.toByte() else bytes[(it - 6) % 6] }
}

private fun ipv4(value: String): InetAddress {
    val octets = value.split('.').map { it.toIntOrNull() }
    require(octets.size == 4 && octets.all { it != null && it in 0..255 } &&
        octets.joinToString(".") == value) { "请填写 IPv4 广播地址" }
    val address = InetAddress.getByAddress(octets.map { requireNotNull(it).toByte() }.toByteArray())
    require(!address.isAnyLocalAddress && !address.isMulticastAddress) { "请填写有效的广播地址" }
    return address
}

fun Route.Bridge.endpoint(): URI {
    require(idPattern.matches(deviceId)) { "设备 ID 需为 1–48 位英文字母、数字、下划线或短横线" }
    val uri = runCatching { URI(origin) }.getOrNull()
    require(uri != null && uri.scheme == "https" && uri.host != null &&
        uri.rawUserInfo == null && uri.rawQuery == null && uri.rawFragment == null &&
        uri.rawPath in listOf("", "/") && (uri.port == -1 || uri.port in 1..65535)) {
        "请输入 HTTPS 地址，只包含主机名和可选端口"
    }
    return uri.resolve("/v1/devices/$deviceId/wake")
}

fun Device.validate() {
    require(name.isNotBlank() && name.length <= 48) { "设备名称需为 1–48 个字符" }
    when (route) {
        is Route.Local -> {
            magicPacket(route.mac)
            ipv4(route.broadcast)
            require(route.port in 1..65535) { "端口需为 1–65535" }
        }
        is Route.Bridge -> {
            route.endpoint()
            require(!route.certificateOnly || route.tls.client != null) { "仅证书模式需要客户端证书" }
        }
    }
}

enum class SendResult(val message: String) {
    SENT("已发送唤醒包，请稍后确认电脑是否开机"),
    DENIED("令牌无效，请重新输入"),
    PROXY_AUTH("请检查反向代理是否已为通过验证的客户端配置桥接令牌"),
    MISSING("未找到设备，请检查桥接地址和设备 ID"),
    WAIT("请求过于频繁，请稍后重试"),
    FAILED("发送失败，请检查网络和桥接配置")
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
