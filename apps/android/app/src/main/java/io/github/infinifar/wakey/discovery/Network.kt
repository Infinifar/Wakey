package io.github.infinifar.wakey.discovery

import io.github.infinifar.wakey.R
import android.net.*
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalContext
import java.net.Inet4Address

data class NetworkInfo(
    val ip: String = "—", val mask: String = "—", val broadcast: String = "255.255.255.255",
    val kind: Int = R.string.offline
)

internal fun subnet(ip: Inet4Address, prefix: Int): Pair<String, String> {
    require(prefix in 0..32)
    val mask = if (prefix == 0) 0 else -1 shl (32 - prefix)
    val address = ip.address.fold(0) { n, octet -> (n shl 8) or (octet.toInt() and 255) }
    fun dotted(number: Int) = (3 downTo 0).joinToString(".") { ((number ushr (it * 8)) and 255).toString() }
    return dotted(mask) to dotted(if (prefix >= 31) -1 else address or mask.inv())
}

@Composable
fun networkInfo(): NetworkInfo {
    val manager = LocalContext.current.getSystemService(ConnectivityManager::class.java)
    var current by remember { mutableStateOf(NetworkInfo()) }
    DisposableEffect(manager) {
        fun refresh() {
            val network = manager.activeNetwork
            val caps = manager.getNetworkCapabilities(network)
            val kind = when {
                caps == null -> R.string.offline
                caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN) -> R.string.vpn
                caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) -> 0
                caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) -> R.string.cellular
                else -> R.string.wired
            }
            val link = manager.getLinkProperties(network)?.linkAddresses?.firstOrNull { it.address is Inet4Address }
            val pair = link?.let { subnet(it.address as Inet4Address, it.prefixLength) }
            current = NetworkInfo(link?.address?.hostAddress ?: "—", pair?.first ?: "—",
                if (kind == 0 || kind == R.string.wired) pair?.second ?: "255.255.255.255"
                else "255.255.255.255", kind)
        }
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onLinkPropertiesChanged(network: Network, link: LinkProperties) = refresh()
            override fun onCapabilitiesChanged(network: Network, caps: NetworkCapabilities) = refresh()
            override fun onLost(network: Network) = refresh()
        }
        refresh()
        manager.registerDefaultNetworkCallback(callback, Handler(Looper.getMainLooper()))
        onDispose { manager.unregisterNetworkCallback(callback) }
    }
    return current
}
