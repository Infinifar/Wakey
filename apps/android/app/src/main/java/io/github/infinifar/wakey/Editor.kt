package io.github.infinifar.wakey

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenDocument
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import java.util.UUID
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

@Composable
fun DeviceEditor(
    device: Device?,
    save: suspend (Device, CertificateImport) -> Unit,
    remove: (Device) -> Unit,
    dismiss: () -> Unit
) {
    val local = device?.route as? Route.Local
    val remote = device?.route as? Route.Bridge
    var bridge by rememberSaveable { mutableStateOf(remote != null) }
    var name by rememberSaveable { mutableStateOf(device?.name.orEmpty()) }
    var mac by rememberSaveable { mutableStateOf(local?.mac.orEmpty()) }
    var broadcast by rememberSaveable { mutableStateOf(local?.broadcast ?: "255.255.255.255") }
    var port by rememberSaveable { mutableStateOf((local?.port ?: 9).toString()) }
    var origin by rememberSaveable { mutableStateOf(remote?.origin ?: "https://") }
    var id by rememberSaveable { mutableStateOf(remote?.deviceId.orEmpty()) }
    var error by remember { mutableStateOf<String?>(null) }
    var deleting by remember { mutableStateOf(false) }

    val scope = rememberCoroutineScope()
    var saving by remember { mutableStateOf(false) }
    var client by remember { mutableStateOf<Uri?>(null) }
    var ca by remember { mutableStateOf<Uri?>(null) }
    var password by remember { mutableStateOf("") }
    var retained by remember { mutableStateOf(remote?.tls ?: StoredTls()) }
    var certificateOnly by remember { mutableStateOf(remote?.certificateOnly ?: false) }
    val hasClient = client != null || retained.client != null
    val selectClient = rememberLauncherForActivityResult(OpenDocument()) { uri ->
        if (uri != null) {
            client = uri
            password = ""
            error = null
        }
    }
    val selectCa = rememberLauncherForActivityResult(OpenDocument()) { uri ->
        if (uri != null) {
            ca = uri
            error = null
        }
    }

    if (device != null && deleting) {
        AlertDialog(onDismissRequest = { deleting = false }, title = { Text("移除 ${device.name}？") },
            text = { Text("只会从本机列表移除这台设备。") },
            confirmButton = {
                TextButton(onClick = { remove(device); dismiss() }) { Text("移除") }
            },
            dismissButton = { TextButton(onClick = { deleting = false }) { Text("取消") } })
        return
    }
    AlertDialog(
        onDismissRequest = { if (!saving) dismiss() },
        title = { Text(if (device == null) "添加设备" else "编辑设备") },
        text = {
            if (saving) {
                LinearProgressIndicator(Modifier.fillMaxWidth())
                return@AlertDialog
            }
            Column(Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Field("设备名称", name) { name = it }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(!bridge, { bridge = false; error = null }, label = { Text("局域网直发") })
                    FilterChip(bridge, { bridge = true; error = null }, label = { Text("桥接") })
                }
                if (bridge) {
                    Field("桥接地址", origin, KeyboardType.Uri) { origin = it }
                    Field("设备 ID", id) { id = it }
                    Text("TLS 认证", style = MaterialTheme.typography.titleSmall)
                    CertificateField("客户端证书 · P12 / PFX", client, retained.client != null,
                        choose = { selectClient.launch(arrayOf("*/*")) },
                        clear = {
                            client = null
                            password = ""
                            retained = retained.copy(client = null)
                            certificateOnly = false
                        })
                    if (client != null) {
                        OutlinedTextField(password, { password = it }, Modifier.fillMaxWidth(),
                            label = { Text("证书密码（可留空）") }, singleLine = true,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                            visualTransformation = PasswordVisualTransformation())
                    }
                    CertificateField("私有 CA · PEM / CRT", ca, retained.ca != null,
                        choose = { selectCa.launch(arrayOf("*/*")) },
                        clear = { ca = null; retained = retained.copy(ca = null) })
                    if (hasClient) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Switch(certificateOnly, { certificateOnly = it })
                            Text("仅用客户端证书", Modifier.padding(start = 12.dp))
                        }
                    }
                    Text(
                        if (hasClient && certificateOnly) "代理须强制验证客户端证书并向桥接注入令牌。"
                        else "首次唤醒时输入桥接令牌。私有 CA 仅用于验证服务端，保留系统信任和域名校验。",
                        style = MaterialTheme.typography.bodySmall
                    )
                } else {
                    Field("MAC 地址", mac, KeyboardType.Ascii) { mac = it }
                    Field("IPv4 广播地址", broadcast, KeyboardType.Decimal) { broadcast = it }
                    Field("UDP 端口", port, KeyboardType.Number) { port = it }
                }
                error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
                if (device != null) {
                    TextButton(onClick = { deleting = true }) {
                        Text("移除设备", color = MaterialTheme.colorScheme.error)
                    }
                }
            }
        },
        confirmButton = {
            Button(enabled = !saving, onClick = {
                val address = origin.trim().removeSuffix("/")
                if (bridge && remote != null && remote.origin != address &&
                    ((retained.client != null && client == null) || (retained.ca != null && ca == null))) {
                    error = "更换桥接地址时，请重新导入或移除原有证书"
                    return@Button
                }
                val route = if (bridge) Route.Bridge(address, id.trim(), retained, hasClient && certificateOnly)
                    else Route.Local(mac.trim(), broadcast.trim(), port.toIntOrNull() ?: 0)
                val next = Device(device?.key ?: UUID.randomUUID().toString(), name.trim(), route)
                val files = CertificateImport(client, password, ca)
                saving = true
                scope.launch {
                    try {
                        save(next, files)
                        dismiss()
                    } catch (cancelled: CancellationException) {
                        throw cancelled
                    } catch (invalid: IllegalArgumentException) {
                        error = invalid.message
                    } catch (invalid: TlsConfigError) {
                        error = invalid.message
                    } catch (_: Exception) {
                        error = "证书读取失败，请重新选择文件"
                    } finally {
                        saving = false
                    }
                }
            }) { Text(if (saving) "验证中…" else "保存") }
        },
        dismissButton = { TextButton(enabled = !saving, onClick = dismiss) { Text("取消") } }
    )
}

@Composable
private fun CertificateField(
    title: String, selected: Uri?, kept: Boolean, choose: () -> Unit, clear: () -> Unit
) {
    val action = when {
        selected != null -> "已选择"
        kept -> "已配置"
        else -> "导入"
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        OutlinedButton(onClick = choose, modifier = Modifier.weight(1f)) {
            Text("$action $title")
        }
        if (selected != null || kept) TextButton(onClick = clear) { Text("移除") }
    }
}

@Composable
private fun Field(label: String, value: String, type: KeyboardType = KeyboardType.Text, change: (String) -> Unit) {
    OutlinedTextField(value, change, Modifier.fillMaxWidth(), label = { Text(label) },
        singleLine = true, keyboardOptions = KeyboardOptions(keyboardType = type))
}

@Composable
fun TokenPrompt(origin: String, dismiss: () -> Unit, send: (String) -> Unit) {
    // Deliberately exclude the token from saved state and persistent storage.
    var token by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text("连接桥接服务") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("令牌将发送至 $origin ，仅在本次会话中保留。")
                OutlinedTextField(token, { token = it.trim() }, singleLine = true,
                    label = { Text("64 位十六进制令牌") },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    visualTransformation = PasswordVisualTransformation())
            }
        },
        confirmButton = {
            Button(onClick = { send(token) }, enabled = tokenPattern.matches(token)) { Text("唤醒") }
        },
        dismissButton = { TextButton(onClick = dismiss) { Text("取消") } }
    )
}
