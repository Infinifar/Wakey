package io.github.infinifar.wakey.ui

import io.github.infinifar.wakey.R
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import io.github.infinifar.wakey.core.*

@Composable
fun PowerPrompt(
    device: Device, action: Power, needsToken: Boolean, needsKey: Boolean,
    close: () -> Unit, confirm: (String?, String?) -> Unit
) {
    val route = device.route as Route.Bridge
    // Keep credentials out of saved instance state, settings and backups.
    var token by remember(device.key) { mutableStateOf("") }
    var secret by remember(device.key) { mutableStateOf("") }
    val enabled = (!needsToken || tokenPattern.matches(token)) &&
        (!needsKey || tokenPattern.matches(secret))
    AlertDialog(onDismissRequest = close,
        title = { Text(stringResource(action.label) + " · " + device.name) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(route.origin + " · " + route.deviceId, style = MaterialTheme.typography.titleSmall)
                Text(stringResource(R.string.power_warning))
                if (needsToken) SecretField(R.string.token, token) { token = it }
                if (needsKey) SecretField(R.string.control_key, secret) { secret = it }
            }
        },
        dismissButton = { TextButton(onClick = close) { Text(stringResource(R.string.cancel)) } },
        confirmButton = {
            Button(onClick = { confirm(token.takeIf { needsToken }, secret.takeIf { needsKey }) },
                enabled = enabled,
                colors = if (action == Power.Shutdown || action == Power.Restart)
                    ButtonDefaults.buttonColors(containerColor = MaterialTheme.colorScheme.error,
                        contentColor = MaterialTheme.colorScheme.onError)
                else ButtonDefaults.buttonColors()) { Text(stringResource(action.label)) }
        })
}

@Composable
private fun SecretField(label: Int, value: String, onChange: (String) -> Unit) {
    OutlinedTextField(value, { onChange(it.trim()) }, Modifier.fillMaxWidth(),
        label = { Text(stringResource(label)) }, singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
        visualTransformation = PasswordVisualTransformation())
}
