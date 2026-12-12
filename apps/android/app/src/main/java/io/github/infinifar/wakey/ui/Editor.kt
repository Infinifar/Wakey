package io.github.infinifar.wakey.ui

import io.github.infinifar.wakey.R
import io.github.infinifar.wakey.core.*
import androidx.compose.ui.res.stringResource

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
    draft: Device?,
    defaultBroadcast: String,
    save: suspend (Device, CertificateImport) -> Unit,
    remove: (Device) -> Unit,
    dismiss: () -> Unit
) {
    val initial = device ?: draft
    val local = initial?.route as? Route.Local
    val remote = initial?.route as? Route.Bridge
    var bridge by rememberSaveable { mutableStateOf(remote != null) }
    var name by rememberSaveable { mutableStateOf(initial?.name.orEmpty()) }
    var mac by rememberSaveable { mutableStateOf(local?.mac.orEmpty()) }
    var broadcast by rememberSaveable { mutableStateOf(local?.broadcast ?: defaultBroadcast) }
    var host by rememberSaveable { mutableStateOf(local?.host.orEmpty()) }
    var port by rememberSaveable { mutableStateOf((local?.port ?: 9).toString()) }
    var origin by rememberSaveable { mutableStateOf(remote?.origin ?: "https://") }
    var power by rememberSaveable { mutableStateOf(remote?.powerEnabled ?: false) }
    var id by rememberSaveable { mutableStateOf(remote?.deviceId.orEmpty()) }
    var error by remember { mutableStateOf<Int?>(null) }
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
        AlertDialog(onDismissRequest = { deleting = false }, title = { Text(stringResource(R.string.remove_prompt, device.name)) },
            confirmButton = {
                TextButton(onClick = { remove(device); dismiss() }) { Text(stringResource(R.string.remove)) }
            },
            dismissButton = { TextButton(onClick = { deleting = false }) { Text(stringResource(R.string.cancel)) } })
        return
    }
    AlertDialog(
        onDismissRequest = { if (!saving) dismiss() },
        title = { Text(if (device == null) stringResource(R.string.no_device) else stringResource(R.string.edit_device)) },
        text = {
            if (saving) {
                LinearProgressIndicator(Modifier.fillMaxWidth())
                return@AlertDialog
            }
            Column(Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (draft != null) Text(stringResource(R.string.verify))
                if (remote?.needsClient == true || remote?.needsCa == true) Text(stringResource(R.string.cert_required))
                Field(stringResource(R.string.device_name), name) { name = it }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(!bridge, { bridge = false; error = null }, label = { Text(stringResource(R.string.local)) })
                    FilterChip(bridge, { bridge = true; error = null }, label = { Text(stringResource(R.string.bridge)) })
                }
                if (bridge) {
                    Field(stringResource(R.string.bridge_origin), origin, KeyboardType.Uri) { origin = it }
                    Field(stringResource(R.string.device_id), id) { id = it }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Switch(power, { power = it })
                        Text(stringResource(R.string.power_controls), Modifier.padding(start = 12.dp))
                    }
                    if (power) Text(stringResource(R.string.power_hint), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.tls), style = MaterialTheme.typography.titleSmall)
                    CertificateField(stringResource(R.string.client), client, retained.client != null,
                        choose = { selectClient.launch(arrayOf("*/*")) },
                        clear = {
                            client = null
                            password = ""
                            retained = retained.copy(client = null)
                            certificateOnly = false
                        })
                    if (client != null) {
                        OutlinedTextField(password, { password = it }, Modifier.fillMaxWidth(),
                            label = { Text(stringResource(R.string.password)) }, singleLine = true,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                            visualTransformation = PasswordVisualTransformation())
                    }
                    CertificateField(stringResource(R.string.ca), ca, retained.ca != null,
                        choose = { selectCa.launch(arrayOf("*/*")) },
                        clear = { ca = null; retained = retained.copy(ca = null) })
                    if (hasClient) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Switch(certificateOnly, { certificateOnly = it })
                            Text(stringResource(R.string.cert_only), Modifier.padding(start = 12.dp))
                        }
                    }
                    Text(
                        if (hasClient && certificateOnly) stringResource(R.string.proxy_hint)
                        else stringResource(R.string.token_hint),
                        style = MaterialTheme.typography.bodySmall
                    )
                } else {
                    Field(stringResource(R.string.target_mac), mac, KeyboardType.Ascii) { mac = it }
                    Field(stringResource(R.string.broadcast), broadcast, KeyboardType.Ascii) { broadcast = it }
                    Field(stringResource(R.string.host), host, KeyboardType.Ascii) { host = it }
                    Field(stringResource(R.string.port), port, KeyboardType.Number) { port = it }
                }
                error?.let { Text(stringResource(it), color = MaterialTheme.colorScheme.error) }
                if (device != null) {
                    TextButton(onClick = { deleting = true }) {
                        Text(stringResource(R.string.remove_device), color = MaterialTheme.colorScheme.error)
                    }
                }
            }
        },
        confirmButton = {
            Button(enabled = !saving, onClick = {
                val address = origin.trim().removeSuffix("/")
                if (bridge && remote != null && remote.origin != address &&
                    ((retained.client != null && client == null) || (retained.ca != null && ca == null))) {
                    error = R.string.cert_required
                    return@Button
                }
                if (bridge && ((remote?.needsClient == true && client == null) ||
                        (remote?.needsCa == true && ca == null))) {
                    error = R.string.cert_required
                    return@Button
                }
                val route = if (bridge) Route.Bridge(address, id.trim(), retained, hasClient && certificateOnly, powerEnabled = power)
                    else Route.Local(mac.trim(), broadcast.trim(), port.toIntOrNull() ?: 0, host.trim())
                val next = Device(device?.key ?: UUID.randomUUID().toString(), name.trim(), route)
                val files = CertificateImport(client, password, ca)
                saving = true
                scope.launch {
                    try {
                        save(next, files)
                        dismiss()
                    } catch (cancelled: CancellationException) {
                        throw cancelled
                    } catch (invalid: InputError) {
                        error = invalid.label
                    } catch (invalid: TlsConfigError) {
                        error = invalid.label
                    } catch (_: Exception) {
                        error = R.string.bad_file
                    } finally {
                        saving = false
                    }
                }
            }) { Text(stringResource(if (saving) R.string.checking else R.string.save)) }
        },
        dismissButton = { TextButton(enabled = !saving, onClick = dismiss) { Text(stringResource(R.string.cancel)) } }
    )
}

@Composable
private fun CertificateField(
    title: String, selected: Uri?, kept: Boolean, choose: () -> Unit, clear: () -> Unit
) {
    val action = when {
        selected != null -> stringResource(R.string.chosen)
        kept -> stringResource(R.string.configured)
        else -> stringResource(R.string.import_file)
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        OutlinedButton(onClick = choose, modifier = Modifier.weight(1f)) {
            Text("$action $title")
        }
        if (selected != null || kept) TextButton(onClick = clear) { Text(stringResource(R.string.remove)) }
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
        title = { Text(stringResource(R.string.bridge)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(stringResource(R.string.session, origin))
                OutlinedTextField(token, { token = it.trim() }, singleLine = true,
                    label = { Text(stringResource(R.string.token)) },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    visualTransformation = PasswordVisualTransformation())
            }
        },
        confirmButton = {
            Button(onClick = { send(token) }, enabled = tokenPattern.matches(token)) { Text(stringResource(R.string.wake)) }
        },
        dismissButton = { TextButton(onClick = dismiss) { Text(stringResource(R.string.cancel)) } }
    )
}
