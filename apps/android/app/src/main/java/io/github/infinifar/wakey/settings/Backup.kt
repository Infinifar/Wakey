package io.github.infinifar.wakey.settings

import android.content.ContentResolver
import android.net.Uri
import io.github.infinifar.wakey.core.Device
import io.github.infinifar.wakey.data.decode
import io.github.infinifar.wakey.data.encode
import java.util.UUID
import org.json.JSONArray
import org.json.JSONObject

private const val LIMIT = 1024 * 1024

data class Backup(
    val devices: List<Device>, val selected: Int, val language: String,
    val dynamicIcon: Boolean? = null
) {
    fun json(): String = JSONObject().apply {
        put("format", "wakey-settings")
        put("version", 1)
        put("language", language)
        put("dynamicIcon", dynamicIcon)
        put("selected", selected)
        put("devices", JSONArray(devices.map { it.encode(portable = true) }))
    }.toString(2)

    fun write(resolver: ContentResolver, uri: Uri) {
        require(uri.scheme == "content")
        val bytes = json().toByteArray()
        require(bytes.size <= LIMIT)
        checkNotNull(resolver.openOutputStream(uri, "wt")).use { it.write(bytes) }
    }

    companion object {
        fun read(resolver: ContentResolver, uri: Uri): Backup {
            require(uri.scheme == "content")
            val bytes = checkNotNull(resolver.openInputStream(uri)).use { stream ->
                val buffer = java.io.ByteArrayOutputStream()
                val chunk = ByteArray(8192)
                while (true) {
                    val n = stream.read(chunk)
                    if (n < 0) break
                    require(buffer.size() + n <= LIMIT)
                    buffer.write(chunk, 0, n)
                }
                buffer.toByteArray()
            }
            return parse(bytes.decodeToString(throwOnInvalidSequence = true))
        }

        fun parse(text: String): Backup {
            val doc = JSONObject(text)
            require(doc.getString("format") == "wakey-settings" && doc.get("version") == 1)
            val language = doc.getString("language")
            require(language.isEmpty() || language in languageTags)
            val array = doc.getJSONArray("devices")
            val devices = List(array.length()) { i ->
                val item = array.getJSONObject(i)
                val profile = item.decode(UUID.randomUUID().toString())
                // Only accept exactly the public fields, types and values we export.
                val clean = profile.encode(portable = true)
                require(item.length() == clean.length() &&
                    clean.keys().asSequence().all { item.get(it) == clean.get(it) })
                profile
            }
            val selected = doc.getInt("selected")
            require(selected in devices.indices || (devices.isEmpty() && selected == -1))
            val dynamicIcon = doc.opt("dynamicIcon")
            require(dynamicIcon == null || dynamicIcon is Boolean)
            return Backup(devices, selected, language, dynamicIcon)
        }
    }
}
