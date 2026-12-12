package io.github.infinifar.wakey

import android.app.Application
import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import java.io.IOException
import javax.net.ssl.SSLException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

private fun Device.encode() = JSONObject().apply {
    put("key", key)
    put("name", name)
    when (route) {
        is Route.Local -> {
            put("mac", route.mac)
            put("broadcast", route.broadcast)
            put("port", route.port)
        }
        is Route.Bridge -> {
            put("origin", route.origin)
            put("id", route.deviceId)
            put("client", route.tls.client)
            put("ca", route.tls.ca)
            put("certificateOnly", route.certificateOnly)
        }
    }
}

private fun JSONObject.decode(): Device {
    val route = if (has("origin")) {
        Route.Bridge(
            getString("origin"), getString("id"),
            StoredTls(
                if (has("client")) getString("client") else null,
                if (has("ca")) getString("ca") else null
            ),
            optBoolean("certificateOnly", false)
        )
    } else {
        Route.Local(getString("mac"), getString("broadcast"), getInt("port"))
    }
    return Device(getString("key"), getString("name"), route).also { it.validate() }
}

class Devices(app: Application) : AndroidViewModel(app) {
    private val storage = app.getSharedPreferences("devices", Context.MODE_PRIVATE)
    private val tokens = mutableMapOf<String, String>()
    private val tls = BridgeTls(::certificateKey)

    var devices by mutableStateOf<List<Device>>(emptyList())
        private set
    var working by mutableStateOf<String?>(null)
        private set
    var needsToken by mutableStateOf<Device?>(null)
        private set
    var message by mutableStateOf<String?>(null)
        private set

    init {
        runCatching {
            val array = JSONArray(storage.getString("profiles", "[]"))
            devices = List(array.length()) { array.getJSONObject(it).decode() }
        }.onFailure { message = "无法读取设备配置" }
    }

    suspend fun save(draft: Device, files: CertificateImport) {
        val device = withContext(Dispatchers.IO) {
            files.applyTo(draft, getApplication<Application>().contentResolver, tls)
        }
        val next = devices.toMutableList()
        val index = next.indexOfFirst { it.key == device.key }
        if (index < 0) next.add(device) else next[index] = device
        update(next, device.key)
    }

    fun remove(device: Device) = update(devices - device, device.key)

    private fun update(next: List<Device>, key: String) {
        tokens.remove(key)
        message = null
        storage.edit { putString("profiles", JSONArray(next.map { it.encode() }).toString()) }
        devices = next
    }

    fun dismissToken() { needsToken = null }

    fun wake(device: Device, supplied: String? = null) {
        if (working != null) return
        val bridge = device.route as? Route.Bridge
        val requiresToken = bridge != null && !bridge.certificateOnly
        val token = supplied ?: tokens[device.key]
        if (requiresToken && token == null) {
            needsToken = device
            return
        }
        needsToken = null
        working = device.key
        message = null
        viewModelScope.launch {
            try {
                val result = withContext(Dispatchers.IO) { sendWake(device, token, tls) }
                if (requiresToken && token != null) {
                    if (result == SendResult.DENIED) tokens.remove(device.key)
                    if (result == SendResult.SENT) tokens[device.key] = token
                }
                message = "${device.name} · ${result.message}"
            } catch (error: TlsConfigError) {
                message = error.message
            } catch (_: SSLException) {
                message = "TLS 验证失败，请检查域名、服务器 CA 和客户端证书"
            } catch (_: IOException) {
                message = SendResult.FAILED.message
            } catch (_: SecurityException) {
                message = "网络访问受限，请检查局域网权限"
            } finally {
                working = null
            }
        }
    }
}
