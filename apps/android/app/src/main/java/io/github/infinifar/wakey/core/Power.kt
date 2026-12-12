package io.github.infinifar.wakey.core

import io.github.infinifar.wakey.R
import javax.net.ssl.HttpsURLConnection

enum class Power(val path: String, val label: Int) {
    Shutdown("shutdown", R.string.shutdown),
    Restart("restart", R.string.restart),
    Sleep("sleep", R.string.sleep),
    Lock("lock", R.string.lock)
}

data class PowerRequest(val action: Power, val key: String)

// A single streamed POST. Never retry an ambiguous power operation or follow redirects.
fun sendPower(device: Device, request: PowerRequest, token: String?, tls: BridgeTls): SendResult {
    device.validate()
    val route = device.route as Route.Bridge
    require(route.powerEnabled && tokenPattern.matches(request.key))
    require(route.certificateOnly || (token != null && tokenPattern.matches(token)))
    val url = route.endpoint().resolve("power/" + request.action.path).toURL()
    val conn = url.openConnection() as HttpsURLConnection
    val body = request.key.toByteArray(Charsets.US_ASCII)
    try {
        tls.socketFactory(device)?.let { conn.sslSocketFactory = it }
        conn.connectTimeout = 5000
        conn.readTimeout = 8000
        conn.instanceFollowRedirects = false
        conn.requestMethod = "POST"
        conn.doOutput = true
        conn.setRequestProperty("Content-Type", "application/octet-stream")
        if (!route.certificateOnly) conn.setRequestProperty("Authorization", "Bearer $token")
        conn.setFixedLengthStreamingMode(body.size)
        conn.outputStream.use { it.write(body) }
        return when (conn.responseCode) {
            200 -> SendResult.SIMULATED
            202 -> SendResult.ACCEPTED
            401 -> if (route.certificateOnly) SendResult.PROXY_AUTH else SendResult.DENIED
            403, 404, 409 -> SendResult.DISABLED
            429 -> SendResult.WAIT
            else -> SendResult.UNCONFIRMED
        }
    } finally {
        body.fill(0)
        conn.disconnect()
    }
}
