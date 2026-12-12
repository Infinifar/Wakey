package io.github.infinifar.wakey
import io.github.infinifar.wakey.core.*

import javax.net.ssl.SSLServerSocket
import javax.net.ssl.SSLSocket
import kotlin.concurrent.thread
import java.io.File
import java.io.IOException
import java.net.InetSocketAddress
import java.security.KeyStore
import java.util.concurrent.LinkedBlockingQueue
import javax.crypto.KeyGenerator
import javax.net.ssl.KeyManagerFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.TrustManagerFactory
import org.junit.Assert.*
import org.junit.ClassRule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class BridgeTlsTest {
    companion object {
        @ClassRule @JvmField val folder = TemporaryFolder()
        private const val PASS = "fixture-password"

        // Generate disposable keys for each test suite. No test private key lives in the repo.
        private fun keytool(name: String, vararg options: String) {
            val tool = File(System.getProperty("java.home"), "bin/keytool").absolutePath
            val process = ProcessBuilder(tool, "-storetype", "PKCS12", "-keystore", "$name.p12",
                "-storepass", PASS, *options).directory(folder.root).redirectErrorStream(true).start()
            val output = process.inputStream.bufferedReader().use { it.readText() }
            check(process.waitFor() == 0) { output }
        }

        private val certs by lazy {
            fun generate(name: String, constraint: String) {
                keytool(name, "-genkeypair", "-keyalg", "EC", "-groupname", "secp256r1",
                    "-dname", "CN=$name", "-alias", name, "-ext", constraint, "-validity", "3")
            }
            generate("ca", "bc=ca:true")
            keytool("ca", "-exportcert", "-alias", "ca", "-file", "ca.pem", "-rfc")
            for (name in listOf("server", "client")) {
                generate(name, "bc=ca:false")
                keytool(name, "-certreq", "-alias", name, "-file", "$name.csr")
                keytool("ca", "-gencert", "-alias", "ca", "-infile", "$name.csr",
                    "-outfile", "$name.crt", "-ext", "eku=${name}Auth", "-ext", "SAN=IP:127.0.0.1")
                keytool(name, "-importcert", "-alias", "ca", "-file", "ca.pem", "-noprompt")
                keytool(name, "-importcert", "-alias", name, "-file", "$name.crt", "-noprompt")
            }
            folder.root
        }
    }

    private val key = KeyGenerator.getInstance("AES").generateKey()
    private val tls = BridgeTls { key }
    private val token = "ab".repeat(32)

    private fun profile(origin: String, password: String = PASS): Device {
        val route = Route.Bridge(origin, "desk")
        val device = Device("one", "电脑", route)
        val stored = StoredTls(
            tls.sealClient(device, File(certs, "client.p12").readBytes(), password),
            tls.sealCa(device, File(certs, "ca.pem").readBytes())
        )
        return device.copy(route = route.copy(tls = stored))
    }

    private fun serverContext(): SSLContext {
        val keys = KeyStore.getInstance("PKCS12")
        File(certs, "server.p12").inputStream().use { keys.load(it, PASS.toCharArray()) }
        val km = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm())
        km.init(keys, PASS.toCharArray())
        val tm = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm())
        tm.init(keys)
        return SSLContext.getInstance("TLS").apply { init(km.keyManagers, tm.trustManagers, null) }
    }

    @Test fun realHandshakeRequiresBothTrustedPeersAndPreservesHostnameChecks() {
        val server = serverContext().serverSocketFactory.createServerSocket() as SSLServerSocket
        server.bind(InetSocketAddress("127.0.0.1", 0))
        server.needClientAuth = true
        val requests = LinkedBlockingQueue<String>()
        val worker = thread(isDaemon = true) {
            while (!server.isClosed) {
                try {
                    (server.accept() as SSLSocket).use { socket ->
                        socket.soTimeout = 5000
                        socket.startHandshake()
                        val headers = socket.inputStream.bufferedReader()
                        val request = headers.readLine() ?: return@use
                        val auth = generateSequence { headers.readLine() }
                            .takeWhile { it.isNotEmpty() }.toList()
                            .firstOrNull { it.startsWith("Authorization:", ignoreCase = true) }
                            ?.substringAfter(": ")
                        val power = request.contains("/power/")
                        if (power) {
                            val body = CharArray(64)
                            var n = 0
                            while (n < 64) {
                                val count = headers.read(body, n, 64 - n)
                                if (count < 0) throw IOException("unexpected EOF")
                                n += count
                            }
                            check(body.concatToString() == "cd".repeat(32))
                        }
                        requests.add("$request ${socket.session.peerPrincipal.name} $auth")
                        val status = if (power) "202 Accepted" else "204 No Content"
                        socket.outputStream.write(
                            "HTTP/1.1 $status\r\nConnection: close\r\n\r\n".toByteArray()
                        )
                    }
                } catch (_: IOException) {
                    // Rejected client, aborted handshake or listener shutdown.
                }
            }
        }
        try {
            val port = server.localPort
            val device = profile("https://127.0.0.1:$port")
            val route = device.route as Route.Bridge
            assertEquals(SendResult.SENT, sendWake(device, token, tls))
            assertEquals("POST /v1/devices/desk/wake HTTP/1.1 CN=client Bearer $token", requests.poll())
            val only = device.copy(route = route.copy(certificateOnly = true))
            assertEquals(SendResult.SENT, sendWake(only, null, tls))
            assertEquals("POST /v1/devices/desk/wake HTTP/1.1 CN=client null", requests.poll())

            val request = PowerRequest(Power.Lock, "cd".repeat(32))
            assertThrows(IllegalArgumentException::class.java) { sendPower(device, request, token, tls) }
            val enabled = device.copy(route = route.copy(powerEnabled = true))
            assertEquals(SendResult.ACCEPTED, sendPower(enabled, request, token, tls))
            assertEquals("POST /v1/devices/desk/power/lock HTTP/1.1 CN=client Bearer $token", requests.poll())
            for (missing in listOf(route.tls.copy(client = null), route.tls.copy(ca = null))) {
                assertThrows(IOException::class.java) {
                    sendWake(device.copy(route = route.copy(tls = missing)), token, tls)
                }
            }
            assertThrows(IOException::class.java) {
                sendWake(profile("https://localhost:$port"), token, tls)
            }
            assertTrue(requests.isEmpty())
        } finally {
            server.close()
            worker.join(5_000)
        }
    }

    @Test fun wrongPasswordAndInvalidCertificatesNeverFallBack() {
        val bad = profile("https://example.test", "wrong-password")
        val failure = assertThrows(TlsConfigError::class.java) { tls.socketFactory(bad) }
        assertFalse(failure.message.orEmpty().contains("wrong-password"))
        val route = bad.route as Route.Bridge
        val invalidCa = StoredTls(ca = tls.sealCa(bad, "not a CA".toByteArray()))
        assertThrows(TlsConfigError::class.java) {
            tls.socketFactory(bad.copy(route = route.copy(tls = invalidCa)))
        }
        assertThrows(IllegalArgumentException::class.java) {
            bad.copy(route = route.copy(tls = StoredTls(), certificateOnly = true)).validate()
        }
        assertNull(tls.socketFactory(bad.copy(route = route.copy(tls = StoredTls()))))
    }

    @Test fun encryptedProfilesCannotBeMovedOrModified() {
        val device = profile("https://first.example")
        val route = device.route as Route.Bridge
        val altered = route.tls.copy(client = route.tls.client!!.dropLast(5) + "AAAAA")
        for (invalid in listOf(
            device.copy(key = "two"),
            device.copy(route = route.copy(origin = "https://second.example")),
            device.copy(route = route.copy(tls = altered))
        )) {
            assertThrows(TlsConfigError::class.java) { tls.socketFactory(invalid) }
        }
    }
}
