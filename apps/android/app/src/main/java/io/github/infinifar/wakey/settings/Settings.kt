package io.github.infinifar.wakey.settings

import io.github.infinifar.wakey.R
import android.app.Activity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import io.github.infinifar.wakey.core.Route
import io.github.infinifar.wakey.data.Devices
import io.github.infinifar.wakey.ui.WakeyIcon
import java.util.Locale
import kotlinx.coroutines.*

@Composable
fun Settings(activity: Activity, model: Devices, close: () -> Unit) {
    val scope = rememberCoroutineScope()
    var languageList by rememberSaveable { mutableStateOf(false) }
    var preview by remember { mutableStateOf<Backup?>(null) }
    var working by remember { mutableStateOf(false) }
    var feedback by remember { mutableStateOf<Int?>(null) }
    fun runFile(block: suspend () -> Unit) {
        working = true
        feedback = null
        scope.launch {
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (_: Exception) {
                feedback = R.string.bad_backup
            } finally {
                working = false
            }
        }
    }
    val export = rememberLauncherForActivityResult(CreateDocument("application/json")) { uri ->
        if (uri != null) runFile {
            val backup = Backup(
                model.devices, model.devices.indexOfFirst { it == model.current },
                activity.language(), model.dynamicIcon
            )
            withContext(Dispatchers.IO) { backup.write(activity.contentResolver, uri) }
            feedback = R.string.backup_done
        }
    }
    val restore = rememberLauncherForActivityResult(OpenDocument()) { uri ->
        if (uri != null) runFile {
            preview = withContext(Dispatchers.IO) { Backup.read(activity.contentResolver, uri) }
        }
    }
    preview?.let { backup ->
        AlertDialog(onDismissRequest = { preview = null }, title = { Text(stringResource(R.string.restore)) },
            text = {
                Column(Modifier.verticalScroll(rememberScrollState())) {
                    Text(stringResource(R.string.restore_hint, backup.devices.size))
                    backup.devices.forEach { device ->
                        Text(device.name + " · " + ((device.route as? Route.Bridge)?.origin
                            ?: stringResource(R.string.local)), Modifier.padding(top = 8.dp))
                    }
                }
            }, confirmButton = {
                Button(onClick = { model.restore(backup); close(); activity.changeLanguage(backup.language) }) {
                    Text(stringResource(R.string.import_file))
                }
            }, dismissButton = {
                TextButton(onClick = { preview = null }) { Text(stringResource(R.string.cancel)) }
            })
        return
    }

    val tag = activity.language()
    @Composable fun titleOf(code: String) = if (code.isEmpty()) stringResource(R.string.system)
        else Locale.forLanguageTag(code).run { getDisplayName(this) }
    AlertDialog(onDismissRequest = close,
        title = { Text(stringResource(if (languageList) R.string.language else R.string.settings)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (languageList) {
                    (listOf("") + languageTags).forEach { code ->
                        TextButton(onClick = { close(); activity.changeLanguage(code) }, Modifier.fillMaxWidth()) {
                            RadioButton(code == tag, onClick = null)
                            Text(titleOf(code), Modifier.weight(1f).padding(start = 12.dp))
                        }
                    }
                } else {
                    TextButton(onClick = { languageList = true }, enabled = !working) {
                        Text(stringResource(R.string.language) + " · " + titleOf(tag))
                    }
                    Row(
                        Modifier.fillMaxWidth().toggleable(model.dynamicIcon, enabled = !working,
                            role = Role.Switch, onValueChange = model::changeIcon)
                            .padding(vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        WakeyIcon(model.dynamicIcon, Modifier.size(36.dp))
                        Text(stringResource(R.string.dynamic_icon), Modifier.weight(1f))
                        Switch(model.dynamicIcon, onCheckedChange = null, enabled = !working)
                    }
                    HorizontalDivider()
                    Text(stringResource(R.string.backup_hint))
                    Button(onClick = { export.launch("Wakey.json") }, Modifier.fillMaxWidth(), enabled = !working) {
                        Text(stringResource(R.string.backup))
                    }
                    OutlinedButton(onClick = { restore.launch(arrayOf("application/json", "text/plain")) },
                        Modifier.fillMaxWidth(), enabled = !working) { Text(stringResource(R.string.restore)) }
                    if (working) LinearProgressIndicator()
                    feedback?.let { Text(stringResource(it)) }
                }
            }
        },
        confirmButton = { TextButton(onClick = close) { Text(stringResource(android.R.string.ok)) } })
}
