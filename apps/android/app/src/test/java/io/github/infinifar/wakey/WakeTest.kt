package io.github.infinifar.wakey
import io.github.infinifar.wakey.core.*

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class WakeTest {
    @Test fun samePacketAsRust() {
        val expected = "ff".repeat(6) + "02abcdef0123".repeat(16)
        val bytes = expected.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
        assertArrayEquals(bytes, magicPacket("02:AB:cd:EF:01:23"))
        assertArrayEquals(bytes, magicPacket("02-ab-cd-ef-01-23"))
    }

    @Test fun rejectInvalidLocalParameters() {
        for (bad in listOf("02-ab:cd:ef:01:23", "ff:ff:ff:ff:ff:ff", "00:00:00:00:00:00", "00:01")) {
            assertThrows(IllegalArgumentException::class.java) { magicPacket(bad) }
        }
        val route = Route.Local("02:ab:cd:ef:01:23", "192.168.1.255", 9)
        Device("a", "电脑", route).validate()
        for (bad in listOf(route.copy(port = 0), route.copy(broadcast = "abc.example"),
            route.copy(broadcast = "255.0.0.256"))) {
            assertThrows(IllegalArgumentException::class.java) { Device("a", "电脑", bad).validate() }
        }
    }

    @Test fun bridgeUsesOnlyHttpsAndAnExplicitId() {
        val route = Route.Bridge("https://home.example:8443/", "desk_1")
        assertEquals("https://home.example:8443/v1/devices/desk_1/wake", route.endpoint().toString())
        for (bad in listOf("http://home.example", "https://user@home.example",
            "https://home.example/?query", "https://home.example/#token", "https://x.invalid/api")) {
            assertThrows(IllegalArgumentException::class.java) { route.copy(origin = bad).endpoint() }
        }
        assertThrows(IllegalArgumentException::class.java) { route.copy(deviceId = "../other").endpoint() }
    }
}
