package io.github.infinifar.wakey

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
    require(uri.scheme == ContentResolver.SCHEME_CONTENT) { "请从系统文件选择器导入证书" }
    val stream = openInputStream(uri) ?: throw TlsConfigError("无法读取证书文件")
    return stream.use {
        val output = ByteArrayOutputStream()
        val buffer = ByteArray(8192)
        while (true) {
            val size = it.read(buffer)
            if (size < 0) break
            require(output.size() + size <= MAX_BYTES) { "证书文件不能超过 512 KiB" }
            output.write(buffer, 0, size)
        }
        require(output.size() > 0) { "证书文件为空" }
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
