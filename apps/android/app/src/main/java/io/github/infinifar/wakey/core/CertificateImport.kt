package io.github.infinifar.wakey.core
import io.github.infinifar.wakey.R

import android.content.ContentResolver
import android.net.Uri
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.io.ByteArrayOutputStream
import java.security.KeyStore
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

private const val KEY_ALIAS = "wakey.tls.v1"
private const val MAX_BYTES = 512 * 1024

fun certificateKey(): SecretKey {
    val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    (keys.getKey(KEY_ALIAS, null) as? SecretKey)?.let { return it }
    val spec = KeyGenParameterSpec.Builder(
        KEY_ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    ).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        .setKeySize(256)
        .build()
    return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
        init(spec)
        generateKey()
    }
}

private fun ContentResolver.readCertificate(uri: Uri): ByteArray {
    if (uri.scheme != ContentResolver.SCHEME_CONTENT) throw TlsConfigError(R.string.bad_file)
    val stream = openInputStream(uri) ?: throw TlsConfigError(R.string.bad_file)
    return stream.use {
        val output = ByteArrayOutputStream()
        val buffer = ByteArray(8192)
        while (true) {
            val size = it.read(buffer)
            if (size < 0) break
            if (output.size() + size > MAX_BYTES) throw TlsConfigError(R.string.bad_file)
            output.write(buffer, 0, size)
        }
        if (output.size() == 0) throw TlsConfigError(R.string.bad_file)
        output.toByteArray()
    }
}

// The editor passes only the existing encrypted fields that the user chose to retain.
class CertificateImport(val client: Uri?, val password: String, val ca: Uri?) {
    fun applyTo(device: Device, resolver: ContentResolver, vault: BridgeTls): Device {
        val route = device.route as? Route.Bridge ?: return device.also { it.validate() }
        val identity = client?.let {
            val bytes = resolver.readCertificate(it)
            try {
                vault.sealClient(device, bytes, password)
            } finally {
                bytes.fill(0)
            }
        } ?: route.tls.client
        val anchors = ca?.let { vault.sealCa(device, resolver.readCertificate(it)) } ?: route.tls.ca
        val updated = device.copy(route = route.copy(tls = StoredTls(identity, anchors)))
        updated.validate()
        vault.socketFactory(updated) // Fail before replacing a working profile.
        return updated
    }
}
