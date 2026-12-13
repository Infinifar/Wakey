package io.github.infinifar.wakey

import io.github.infinifar.wakey.core.*
import io.github.infinifar.wakey.data.*
import io.github.infinifar.wakey.discovery.*
import io.github.infinifar.wakey.settings.Backup
import org.json.JSONObject
import java.net.Inet4Address
import java.net.InetAddress
import org.junit.Assert.*
import org.junit.Test

class ProfilesTest {
    private val local = Device("original", "Desktop", Route.Local("02:ab:cd:ef:01:23", "10.0.0.255", 9, "10.0.0.2"))
    private val bridge = Device("secret-key", "Work", Route.Bridge(
        "https://host.local:8443", "desk", StoredTls("private-identity", "private-ca"), true))

    @Test fun portableSettingsPreserveRoutesButNeverTrustOrReuseSecrets() {
        val text = Backup(listOf(local, bridge), 1, "zh-Hant").json()
        for (secret in listOf("secret-key", "private-identity", "private-ca", "original", "token", "password")) {
            assertFalse(text.contains(secret))
        }
        val restored = Backup.parse(text)
        assertEquals(1, restored.selected)
        assertEquals("zh-Hant", restored.language)
        assertEquals(local.route, restored.devices.first().route)
        val copy = restored.devices[1]
        assertNotEquals(bridge.key, copy.key)
        val route = copy.route as Route.Bridge
        assertTrue(route.needsClient && route.needsCa && route.certificateOnly)
        assertEquals(StoredTls(), route.tls)
        assertThrows(InputError::class.java) { copy.validate() }
        assertEquals(copy, copy.encode().decode())
        assertEquals(bridge, bridge.encode().decode())
    }

    @Test fun iconPreferenceRoundTripsAndLegacyBackupsLeaveItUnspecified() {
        val legacy = Backup(emptyList(), -1, "")
        assertNull(Backup.parse(legacy.json()).dynamicIcon)
        for (choice in listOf(true, false)) {
            assertEquals(choice, Backup.parse(legacy.copy(dynamicIcon = choice).json()).dynamicIcon)
        }
        val invalid = JSONObject(legacy.json()).put("dynamicIcon", "false")
        assertThrows(IllegalArgumentException::class.java) { Backup.parse(invalid.toString()) }
    }

    @Test fun invalidBackupIsRejectedAsAWhole() {
        for ((field, value) in listOf("version" to 3, "selected" to 193, "language" to "no-such-tag")) {
            val obj = JSONObject(Backup(listOf(local), 0, "fr").json()).put(field, value)
            assertThrows(IllegalArgumentException::class.java) { Backup.parse(obj.toString()) }
        }
        for ((field, value) in listOf("origin" to "http://example.org", "id" to "bad/id", "client" to "blob")) {
            val obj = JSONObject(Backup(listOf(local, bridge), 0, "").json())
            obj.getJSONArray("devices").getJSONObject(1).put(field, value)
            assertThrows(IllegalArgumentException::class.java) { Backup.parse(obj.toString()) }
        }
    }

    @Test fun legacyDeviceStillLoadsAndDifferentServersKeepIdenticalIdsApart() {
        val old = local.encode().apply { remove("host") }.decode()
        assertEquals("", (old.route as Route.Local).host)
        val a = candidate(WAKEY, "a", null, "", mapOf("v" to "1", "origin" to "https://a.local", "id" to "desk"))!!
        val b = candidate(WAKEY, "b", null, "", mapOf("v" to "1", "origin" to "https://b.local", "id" to "desk"))!!
        assertNotEquals(a.group(), b.group())
        assertTrue(a.route.needsLan())
        assertEquals(3, listOf(a, b, old).groupBy { it.group() }.size)
    }

    @Test fun rejectInsecureAnnouncementsAndDoNotInventAMac() {
        for (url in listOf("http://a.local", "https://user@a.local", "https://a.local/?pw")) {
            assertNull(candidate(WAKEY, "test", null, "", mapOf("origin" to url, "v" to "1", "id" to "desk")))
        }
        val result = candidate("_workstation._tcp.", "desk [02:ab:cd:ef:01:23]", "10.0.0.2", "10.0.0.255", emptyMap())!!
        assertEquals(local.route, result.route)
        val incomplete = candidate("_smb._tcp.", "tablet", "10.0.0.4", "10.0.0.255", emptyMap())!!
        assertThrows(InputError::class.java) { incomplete.validate() }
    }

    @Test fun subnetMathHandlesNonClassfulNetworks() {
        val ip = InetAddress.getByName("10.0.20.56") as Inet4Address
        assertEquals("255.255.252.0" to "10.0.23.255", subnet(ip, 22))
        assertEquals("255.255.255.224" to "10.0.20.63", subnet(ip, 27))
        assertEquals("255.255.255.255", subnet(ip, 32).second)
    }
}
