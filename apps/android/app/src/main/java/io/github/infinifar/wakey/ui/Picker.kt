package io.github.infinifar.wakey.ui

import io.github.infinifar.wakey.R
import android.net.nsd.NsdManager
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import io.github.infinifar.wakey.core.*
import io.github.infinifar.wakey.data.group
import io.github.infinifar.wakey.discovery.LanDiscovery
import kotlinx.coroutines.delay

@Composable
fun Picker(saved: List<Device>, searching: Boolean, broadcast: String, onPick: (Device) -> Unit,
    onAdd: () -> Unit, retry: () -> Unit, close: () -> Unit) {
    var results by remember { mutableStateOf(if (searching) emptyList() else saved) }
    var progress by remember { mutableStateOf(searching) }
    var error by remember { mutableStateOf<Int?>(null) }
    if (progress) {
        val nsd = LocalContext.current.getSystemService(NsdManager::class.java)
        DisposableEffect(nsd, broadcast) {
            val session = LanDiscovery(nsd, broadcast, { results = it }, { error = it; progress = false })
            session.start()
            onDispose { session.close() }
        }
        LaunchedEffect(Unit) { delay(12000); progress = false }
    }
    AlertDialog(onDismissRequest = close,
        title = { Text(stringResource(if (searching) R.string.discovery else R.string.choose_device)) },
        text = {
            LazyColumn(Modifier.fillMaxWidth().heightIn(max = 440.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (searching) item {
                    Text(stringResource(R.string.verify), style = MaterialTheme.typography.bodyMedium)
                    if (progress) {
                        Text(stringResource(R.string.searching), Modifier.padding(vertical = 10.dp))
                        LinearProgressIndicator(Modifier.fillMaxWidth())
                    } else if (results.isEmpty()) Text(stringResource(error ?: R.string.empty))
                }
                results.groupBy { it.group() }.forEach { (group, devices) ->
                    item {
                        Text(group ?: stringResource(R.string.local), Modifier.padding(top = 8.dp),
                            color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleSmall)
                    }
                    items(devices, key = { it.key }) { device ->
                        Surface(onClick = { onPick(device) }, color = MaterialTheme.colorScheme.surfaceContainerHighest,
                            shape = RoundedCornerShape(18.dp)) {
                            Column(Modifier.fillMaxWidth().padding(14.dp)) {
                                Text(device.name, style = MaterialTheme.typography.titleMedium)
                                val detail = when (val route = device.route) {
                                    is Route.Local -> listOf(route.host, route.mac).filter { it.isNotBlank() }.joinToString(" · ")
                                    is Route.Bridge -> route.deviceId + if (route.tls.client != null || route.needsClient) " · mTLS" else ""
                                }
                                Text(detail, style = MaterialTheme.typography.bodyMedium)
                            }
                        }
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = onAdd) { Text(stringResource(R.string.manual)) } },
        dismissButton = {
            if (searching && !progress) TextButton(onClick = retry) { Text(stringResource(R.string.retry)) }
            else TextButton(onClick = close) { Text(stringResource(R.string.cancel)) }
        })
}
