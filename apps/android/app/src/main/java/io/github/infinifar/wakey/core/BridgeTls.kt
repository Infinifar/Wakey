package io.github.infinifar.wakey.core
import io.github.infinifar.wakey.R

import java.io.ByteArrayOutputStream
import java.io.DataInputStream
import java.io.DataOutputStream
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.CertificateException
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.net.ssl.KeyManager
import javax.net.ssl.KeyManagerFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.TrustManagerFactory
import javax.net.ssl.X509TrustManager

/** Both fields hold only versioned AES-GCM ciphertext, never a URI or password. */
data class StoredTls(val client: String? = null, val ca: String? = null)

class TlsConfigError(val label: Int) : Exception()

private inline fun <T> checked(message: Int, operation: () -> T): T = try {
    operation()
} catch (_: Exception) {
    // Providers may include file names, aliases or other sensitive details in errors.
    throw TlsConfigError(message)
}

private fun clientManagers(bytes: ByteArray, password: CharArray): Array<KeyManager> {
    val store = KeyStore.getInstance("PKCS12")
    bytes.inputStream().use { store.load(it, password) }
    val alias = store.aliases().toList().single { store.isKeyEntry(it) }
    require(store.getKey(alias, password) is PrivateKey)
    val leaf = store.getCertificate(alias) as X509Certificate
    leaf.checkValidity()
    leaf.extendedKeyUsage?.let { require("1.3.6.1.5.5.7.3.2" in it || "2.5.29.37.0" in it) }
    return KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm()).run {
        init(store, password)
        keyManagers
    }
}

private fun trust(store: KeyStore?): X509TrustManager =
    TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm()).run {
        init(store)
        trustManagers.filterIsInstance<X509TrustManager>().first()
    }

private fun privateCa(bytes: ByteArray): X509TrustManager {
    val certs = bytes.inputStream().use {
        CertificateFactory.getInstance("X.509").generateCertificates(it)
    }
    require(certs.isNotEmpty())
    val anchors = KeyStore.getInstance(KeyStore.getDefaultType()).apply { load(null) }
    certs.forEachIndexed { index, cert ->
        require(cert is X509Certificate && cert.basicConstraints >= 0)
        cert.checkValidity()
        anchors.setCertificateEntry("ca-$index", cert)
    }
    return trust(anchors)
}

private class AdditionalCa(
    private val system: X509TrustManager,
    private val extra: X509TrustManager
) : X509TrustManager {
    // Additional trust is restricted to validating the server of this one profile.
    override fun checkClientTrusted(chain: Array<out X509Certificate>, authType: String) {
        system.checkClientTrusted(chain, authType)
    }

    override fun checkServerTrusted(chain: Array<out X509Certificate>, authType: String) {
        try {
            system.checkServerTrusted(chain, authType)
        } catch (_: CertificateException) {
            extra.checkServerTrusted(chain, authType)
        }
    }

    override fun getAcceptedIssuers(): Array<X509Certificate> = system.acceptedIssuers + extra.acceptedIssuers
}

/** One scope per device and HTTPS origin. The key is non-exportable on Android. */
class BridgeTls(private val key: () -> SecretKey) {
    private fun aad(device: Device, purpose: String): ByteArray {
        val route = device.route as Route.Bridge
        return "wakey.v1|${device.key}|${route.origin}|$purpose".toByteArray()
    }

    private fun encrypt(device: Device, purpose: String, bytes: ByteArray): String =
        checked(R.string.tls_failed) {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, key())
            require(cipher.iv.size == 12)
            cipher.updateAAD(aad(device, purpose))
            "v1." + Base64.getEncoder().encodeToString(cipher.iv + cipher.doFinal(bytes))
        }

    private fun decrypt(device: Device, purpose: String, blob: String): ByteArray =
        checked(R.string.cert_required) {
            require(blob.startsWith("v1."))
            val packed = Base64.getDecoder().decode(blob.substring(3))
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, packed, 0, 12))
            cipher.updateAAD(aad(device, purpose))
            cipher.doFinal(packed, 12, packed.size - 12)
        }

    fun sealClient(device: Device, pkcs12: ByteArray, password: String): String {
        val packed = ByteArrayOutputStream()
        DataOutputStream(packed).use {
            it.writeUTF(password)
            it.write(pkcs12)
        }
        val bytes = packed.toByteArray()
        return try {
            encrypt(device, "client", bytes)
        } finally {
            bytes.fill(0)
        }
    }

    fun sealCa(device: Device, bytes: ByteArray) = encrypt(device, "ca", bytes)

    // Called on save and before each request. Do not reuse TLS sessions across profiles.
    fun socketFactory(device: Device): SSLSocketFactory? {
        val route = device.route as Route.Bridge
        val files = route.tls
        if (files.client == null && files.ca == null) return null
        val managers = files.client?.let {
            val bytes = decrypt(device, "client", it)
            try {
                checked(R.string.bad_client) {
                    val input = DataInputStream(bytes.inputStream())
                    val password = input.readUTF().toCharArray()
                    val identity = input.readBytes()
                    try {
                        clientManagers(identity, password)
                    } finally {
                        identity.fill(0)
                        password.fill(0.toChar())
                    }
                }
            } finally {
                bytes.fill(0)
            }
        }
        val extra = files.ca?.let {
            val bytes = decrypt(device, "ca", it)
            checked(R.string.bad_ca) { privateCa(bytes) }
        }
        return checked(R.string.tls_failed) {
            val system = trust(null)
            val verifier = if (extra == null) system else AdditionalCa(system, extra)
            SSLContext.getInstance("TLS").apply {
                init(managers, arrayOf(verifier), null)
            }.socketFactory
        }
    }
}
