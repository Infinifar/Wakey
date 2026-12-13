package io.github.infinifar.wakey

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.infinifar.wakey.core.*
import io.github.infinifar.wakey.data.Devices
import io.github.infinifar.wakey.discovery.networkInfo
import io.github.infinifar.wakey.settings.*
import io.github.infinifar.wakey.ui.*
import kotlinx.coroutines.*

class WakeyActivity : ComponentActivity() {
    override fun attachBaseContext(newBase: Context) = super.attachBaseContext(newBase.localized())

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { WakeTheme { App(this) } }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
internal fun WakeTheme(content: @Composable () -> Unit) {
    val context = LocalContext.current
    val scheme = if (isSystemInDarkTheme()) dynamicDarkColorScheme(context).copy(
        background = Color(0xff09080a), surface = Color(0xff101012), surfaceContainer = Color(0xff1c1a1f)
    ) else dynamicLightColorScheme(context)
    MaterialExpressiveTheme(colorScheme = scheme, content = content)
}

@Composable
private fun App(activity: WakeyActivity, model: Devices = viewModel()) {
    val network = networkInfo()
    var panel by rememberSaveable { mutableStateOf<Action?>(null) }
    var power by remember { mutableStateOf<Power?>(null) }
    var draft by remember { mutableStateOf<Device?>(null) }
    var pending by remember { mutableStateOf<(() -> Unit)?>(null) }
    var resolving by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    fun close() { panel = null; draft = null }
    val permission = rememberLauncherForActivityResult(RequestPermission()) { allowed ->
        val resume = pending
        pending = null
        if (allowed) resume?.invoke() else model.message = R.string.lan_needed
    }
    fun access(device: Device?, block: () -> Unit) {
        if (pending != null || resolving || model.busy) return
        if (Build.VERSION.SDK_INT < 37 || activity.checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK)
            == PackageManager.PERMISSION_GRANTED) {
            block()
            return
        }
        scope.launch {
            resolving = true
            try {
                val local = device == null || withContext(Dispatchers.IO) { device.route.needsLan() }
                if (!local) block() else {
                    pending = block
                    permission.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
                }
            } finally {
                resolving = false
            }
        }
    }
    fun discover() = access(null) { panel = Action.Discover }
    fun act(action: Action) {
        val device = model.current
        when (action) {
            Action.Discover -> discover()
            Action.Wake, Action.Check -> if (device != null) access(device) {
                model.runAction(device, action == Action.Check)
            }
            Action.Switch -> panel = if (device == null) Action.Add else Action.Switch
            Action.Help -> model.message = R.string.status_hint
            else -> panel = action
        }
    }
    Dashboard(model.current, if (resolving) R.string.checking else model.status,
        model.busy || resolving, network, { power = it }, ::act, model.dynamicIcon)
    power?.let { action ->
        model.current?.let { device ->
            PowerPrompt(device, action, model.needsToken(device), model.needsControlKey(device),
                close = { power = null }) { token, key ->
                power = null
                access(device) { model.control(device, action, token, key) }
            }
        }
    }
    when (panel) {
        Action.Add, Action.Edit -> DeviceEditor(if (panel == Action.Edit) model.current else null,
            draft, network.broadcast, model::save, model::remove, ::close)
        Action.Settings -> Settings(activity, model, ::close)
        Action.Switch, Action.Discover -> Picker(model.devices, panel == Action.Discover, network.broadcast,
            onPick = { selected ->
                if (panel == Action.Discover) { draft = selected; panel = Action.Add }
                else { model.select(selected); close() }
            }, onAdd = { panel = Action.Add },
            retry = { close(); scope.launch { withFrameNanos { }; discover() } }, close = ::close)
        else -> Unit
    }
    model.needsToken?.let { device ->
        TokenPrompt((device.route as Route.Bridge).origin, model::dismissToken) { token ->
            model.dismissToken()
            access(device) { model.runAction(device, false, token) }
        }
    }
    model.message?.let { message ->
        val settings = message == R.string.lan_needed
        AlertDialog(onDismissRequest = { model.message = null },
            text = { Text(stringResource(message)) },
            confirmButton = {
                TextButton(onClick = {
                    model.message = null
                    if (settings) activity.startActivity(Intent(ACTION_APPLICATION_DETAILS_SETTINGS,
                        Uri.fromParts("package", activity.packageName, null)))
                }) { Text(stringResource(if (settings) R.string.settings else android.R.string.ok)) }
            }, dismissButton = {
                if (settings) TextButton(onClick = { model.message = null }) { Text(stringResource(R.string.cancel)) }
            })
    }
}
