package io.github.infinifar.wakey.discovery

import io.github.infinifar.wakey.core.*
import java.util.UUID

const val WAKEY = "_wakey._tcp."
internal val serviceTypes = listOf(WAKEY, "_workstation._tcp.", "_smb._tcp.")

internal fun candidate(
    type: String, name: String, ip: String?, broadcast: String, txt: Map<String, String>
): Device? {
    if (type !in serviceTypes) return null
    val route = if (type == WAKEY) {
        if (txt["v"] != "1") return null
        val origin = txt["origin"]?.removeSuffix("/") ?: return null
        val bridge = Route.Bridge(origin, txt["id"] ?: return null)
        if (runCatching { bridge.endpoint() }.isFailure) return null
        bridge
    } else {
        val address = ip ?: return null
        val mac = (txt["mac"] ?: name.substringAfterLast('[', "").removeSuffix("]")).trim()
        Route.Local(mac.takeIf { runCatching { magicPacket(it) }.isSuccess }.orEmpty(), broadcast, 9, address)
    }
    val label = if (route is Route.Bridge) route.deviceId else name.substringBefore(" [")
    val clean = label.filterNot { it.isISOControl() || it.category == CharCategory.FORMAT }.trim().take(48)
    if (clean.isEmpty()) return null
    return Device(UUID.randomUUID().toString(), clean, route)
}
