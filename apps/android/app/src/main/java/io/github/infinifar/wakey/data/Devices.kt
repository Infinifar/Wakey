package io.github.infinifar.wakey.data

import io.github.infinifar.wakey.R
import android.app.Application
import androidx.compose.runtime.*
import androidx.core.content.edit
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.github.infinifar.wakey.core.*
import io.github.infinifar.wakey.settings.Backup
import io.github.infinifar.wakey.settings.dynamicIconEnabled
import io.github.infinifar.wakey.settings.selectLauncherIcon
import javax.net.ssl.SSLException
import kotlinx.coroutines.*
import org.json.JSONArray

class Devices(app: Application) : AndroidViewModel(app) {
    private val storage = app.getSharedPreferences("devices", 0)
    private val tokens = mutableMapOf<String, String>()
    private val controlKeys = mutableMapOf<String, String>()
    private val tls = BridgeTls(::certificateKey)

    var dynamicIcon by mutableStateOf(app.dynamicIconEnabled())
        private set
    var devices by mutableStateOf<List<Device>>(emptyList())
        private set
    var current by mutableStateOf<Device?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var needsToken by mutableStateOf<Device?>(null)
        private set
    var message by mutableStateOf<Int?>(null)
    var status by mutableIntStateOf(R.string.unknown)
        private set

    init {
        runCatching {
            val array = JSONArray(storage.getString("profiles", "[]"))
            devices = List(array.length()) { array.getJSONObject(it).decode() }
            val key = storage.getString("selected", null)
            current = devices.find { it.key == key } ?: devices.firstOrNull()
        }.onFailure { message = R.string.failed }
    }

    suspend fun save(draft: Device, files: CertificateImport) {
        val device = withContext(Dispatchers.IO) {
            files.applyTo(draft, getApplication<Application>().contentResolver, tls)
        }
        val next = devices.toMutableList()
        val index = next.indexOfFirst { it.key == device.key }
        if (index < 0) next.add(device) else next[index] = device
        tokens.remove(device.key)
        controlKeys.remove(device.key)
        update(next, device)
    }

    fun remove(device: Device) {
        tokens.remove(device.key)
        val next = devices - device
        update(next, next.firstOrNull())
    }

    fun select(device: Device) = update(devices, device)

    fun changeIcon(dynamic: Boolean) {
        if (dynamic == dynamicIcon) return
        val app = getApplication<Application>()
        runCatching { app.selectLauncherIcon(dynamic) }
            .onFailure { message = R.string.icon_failed }
        dynamicIcon = app.dynamicIconEnabled()
    }

    fun restore(backup: Backup) {
        // New keys keep imports isolated from all existing tokens and encrypted identities.
        update(devices + backup.devices, backup.devices.getOrNull(backup.selected) ?: current)
        message = R.string.restored
        backup.dynamicIcon?.let(::changeIcon)
    }

    private fun update(next: List<Device>, selected: Device?) {
        status = R.string.unknown
        message = null
        needsToken = null
        storage.edit {
            if (next !== devices) putString("profiles", JSONArray(next.map { it.encode() }).toString())
            putString("selected", selected?.key)
        }
        devices = next
        current = selected
    }

    fun dismissToken() { needsToken = null }

    fun needsToken(device: Device) = (device.route as? Route.Bridge)?.certificateOnly == false &&
        device.key !in tokens

    fun needsControlKey(device: Device) = device.key !in controlKeys

    fun control(device: Device, action: Power, token: String?, secret: String?) {
        if ((device.route as? Route.Bridge)?.powerEnabled != true) return
        val key = secret ?: controlKeys[device.key] ?: return
        if (needsToken(device) && token == null) return
        runAction(device, false, token, PowerRequest(action, key))
    }

    fun runAction(device: Device, probe: Boolean, supplied: String? = null, power: PowerRequest? = null) {
        if (busy || current != device) return
        needsToken = null
        message = null
        val route = device.route
        try {
            device.validate()
        } catch (error: InputError) {
            message = error.label
            return
        }
        if (probe && route is Route.Local && route.host.isEmpty()) {
            message = R.string.host_needed
            return
        }
        val requiresToken = route is Route.Bridge && !route.certificateOnly
        val token = supplied ?: tokens[device.key]
        if (!probe && requiresToken && token == null) {
            if (power != null) return
            needsToken = device
            return
        }
        busy = true
        status = if (probe) R.string.checking else R.string.sending
        viewModelScope.launch {
            try {
                if (probe) {
                    val ok = withContext(Dispatchers.IO) { reachable(device, tls) }
                    status = if (ok) R.string.online else R.string.timeout
                } else {
                    val result = withContext(Dispatchers.IO) {
                        if (power == null) sendWake(device, token, tls) else sendPower(device, power, token, tls)
                    }
                    val acknowledged = result == SendResult.ACCEPTED || result == SendResult.SIMULATED
                    if (power != null) {
                        if (acknowledged) controlKeys[device.key] = power.key else controlKeys.remove(device.key)
                    }
                    if (requiresToken && token != null) {
                        if (result == SendResult.DENIED) tokens.remove(device.key)
                        if (result == SendResult.SENT || acknowledged) tokens[device.key] = token
                    }
                    if (result == SendResult.SENT) status = R.string.sent else message = result.message
                }
            } catch (error: TlsConfigError) {
                message = error.label
            } catch (_: SSLException) {
                message = R.string.tls_failed
            } catch (_: SecurityException) {
                message = R.string.lan_needed
            } catch (_: java.io.IOException) {
                if (probe) status = R.string.timeout
                else message = if (power == null) R.string.failed else R.string.power_unknown
            } finally {
                if (message != null) status = R.string.unknown
                busy = false
            }
        }
    }
}
