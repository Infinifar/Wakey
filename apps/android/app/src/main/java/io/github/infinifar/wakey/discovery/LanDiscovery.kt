package io.github.infinifar.wakey.discovery

import io.github.infinifar.wakey.R
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import io.github.infinifar.wakey.core.Device
import java.net.Inet4Address

/** DNS-SD only. Serialize resolutions because Android 12 allows a single outstanding request. */
@Suppress("DEPRECATION")
internal class LanDiscovery(
    private val nsd: NsdManager,
    private val broadcast: String,
    private val publish: (List<Device>) -> Unit,
    private val failure: (Int) -> Unit
) : AutoCloseable {
    private val main = Handler(Looper.getMainLooper())
    private val listeners = mutableListOf<NsdManager.DiscoveryListener>()
    private val services = mutableMapOf<String, NsdServiceInfo>()
    private val results = linkedMapOf<String, Device>()
    private val queue = ArrayDeque<Pair<String, NsdServiceInfo>>()
    private var active: NsdManager.ResolveListener? = null
    private var closed = false

    private fun update() = publish(results.values.distinctBy { it.route })

    fun start() {
        for (type in serviceTypes) {
            val listener = object : NsdManager.DiscoveryListener {
                override fun onDiscoveryStarted(t: String) = Unit
                override fun onDiscoveryStopped(t: String) = Unit
                override fun onStopDiscoveryFailed(t: String, error: Int) = Unit
                override fun onStartDiscoveryFailed(t: String, error: Int) {
                    main.post {
                        listeners.remove(this)
                        if (!closed && listeners.isEmpty()) failure(R.string.failed)
                    }
                }
                override fun onServiceFound(info: NsdServiceInfo) {
                    main.post {
                        val key = type + info.serviceName
                        if (!closed && key !in services && services.size < 64 && queue.size < 64) {
                            services[key] = info
                            queue.addLast(type to info)
                            resolveNext()
                        }
                    }
                }
                override fun onServiceLost(info: NsdServiceInfo) {
                    main.post {
                        if (!closed) {
                            val key = type + info.serviceName
                            services.remove(key)
                            results.remove(key)
                            update()
                        }
                    }
                }
            }
            try {
                nsd.discoverServices(type, NsdManager.PROTOCOL_DNS_SD, listener)
                listeners.add(listener)
            } catch (_: SecurityException) {
                failure(R.string.lan_needed)
                return
            } catch (_: RuntimeException) {
                if (listeners.isEmpty() && type == serviceTypes.last()) failure(R.string.failed)
            }
        }
    }

    private fun resolveNext() {
        if (closed || active != null) return
        val (type, original) = queue.removeFirstOrNull() ?: return
        val key = type + original.serviceName
        val callback = object : NsdManager.ResolveListener {
            override fun onServiceResolved(info: NsdServiceInfo) = finish(info)
            override fun onResolveFailed(info: NsdServiceInfo, error: Int) = finish(null)
            fun finish(info: NsdServiceInfo?) {
                main.post {
                    if (closed || active !== this) return@post
                    active = null
                    if (info != null && services[key] === original) {
                        val addresses = if (Build.VERSION.SDK_INT >= 34) info.hostAddresses else listOfNotNull(info.host)
                        val ip = addresses.filterIsInstance<Inet4Address>().firstOrNull()?.hostAddress
                        val txt = info.attributes.mapValues { it.value?.decodeToString().orEmpty() }
                        candidate(type, info.serviceName, ip, broadcast, txt)?.let {
                            results[key] = it
                            update()
                        }
                    }
                    resolveNext()
                }
            }
        }
        active = callback
        try {
            nsd.resolveService(original, callback)
        } catch (_: SecurityException) {
            failure(R.string.lan_needed)
        } catch (_: RuntimeException) {
            callback.finish(null)
        }
    }

    override fun close() {
        closed = true
        listeners.forEach { runCatching { nsd.stopServiceDiscovery(it) } }
        if (Build.VERSION.SDK_INT >= 34) active?.let { runCatching { nsd.stopServiceResolution(it) } }
        main.removeCallbacksAndMessages(null)
    }
}
