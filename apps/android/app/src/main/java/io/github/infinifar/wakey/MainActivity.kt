package io.github.infinifar.wakey

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { WakeTheme { Dashboard() } }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun WakeTheme(content: @Composable () -> Unit) {
    val scheme = if (isSystemInDarkTheme()) darkColorScheme(
        primary = Color(0xFF8FDCCE), onPrimary = Color(0xFF003730),
        primaryContainer = Color(0xFF154E46), onPrimaryContainer = Color(0xFFB0F4E5),
        secondaryContainer = Color(0xFF394C23), onSecondaryContainer = Color(0xFFD7F8B1),
        background = Color(0xFF0F1716), surfaceContainer = Color(0xFF1C2927)
    ) else lightColorScheme(
        primary = Color(0xFF00695D), onPrimary = Color.White,
        primaryContainer = Color(0xFFBCF5E9), onPrimaryContainer = Color(0xFF003C34),
        secondaryContainer = Color(0xFFD7F8B1), onSecondaryContainer = Color(0xFF20340C),
        background = Color(0xFFF5FAF8), surfaceContainer = Color(0xFFE7F0ED)
    )
    MaterialExpressiveTheme(colorScheme = scheme, content = content)
}

@Composable
private fun PowerMark(modifier: Modifier) {
    val ink = LocalContentColor.current
    Canvas(modifier) {
        val d = size.minDimension
        val width = d * .09f
        drawArc(ink, -54f, 288f, false, Offset(d * .12f, d * .15f),
            androidx.compose.ui.geometry.Size(d * .76f, d * .76f),
            style = Stroke(width, cap = StrokeCap.Round))
        drawLine(ink, Offset(d / 2, d * .06f), Offset(d / 2, d * .48f), width, StrokeCap.Round)
    }
}

@Composable
private fun Dashboard(model: Devices = viewModel()) {
    var editing by remember { mutableStateOf<Device?>(null) }
    var adding by remember { mutableStateOf(false) }
    val colors = MaterialTheme.colorScheme
    val type = MaterialTheme.typography
    val enabled = model.working == null
    Scaffold { insets ->
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(insets),
            horizontalAlignment = Alignment.CenterHorizontally,
            contentPadding = PaddingValues(horizontal = 20.dp, vertical = 24.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            item {
                Column(Modifier.widthIn(max = 600.dp).fillMaxWidth()) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Surface(shape = RoundedCornerShape(13.dp), color = colors.primary) {
                            PowerMark(Modifier.padding(8.dp).size(24.dp))
                        }
                        Text("Wakey", Modifier.padding(start = 10.dp), style = type.titleLarge,
                            fontWeight = FontWeight.Bold)
                    }
                    Spacer(Modifier.height(32.dp))
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("我的设备", Modifier.weight(1f), style = type.headlineMedium,
                            fontWeight = FontWeight.Bold)
                        if (model.devices.isNotEmpty()) {
                            FilledTonalButton(onClick = { adding = true }, enabled = enabled) {
                                Text("＋ 添加")
                            }
                        }
                    }
                }
            }
            if (model.devices.isEmpty()) {
                item {
                    Surface(Modifier.widthIn(max = 600.dp).fillMaxWidth(),
                        shape = RoundedCornerShape(36.dp), color = colors.primaryContainer) {
                        Column(Modifier.padding(28.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
                            PowerMark(Modifier.size(64.dp))
                            Text("从第一台电脑开始", style = type.headlineSmall, fontWeight = FontWeight.Bold)
                            Text("在同一 Wi-Fi 下直接唤醒，或连接家里的桥接服务。请先在电脑上开启网络唤醒。")
                            Button(onClick = { adding = true }, Modifier.heightIn(min = 52.dp)) {
                                Text("＋ 添加设备", style = type.titleMedium)
                            }
                        }
                    }
                }
            }
            item {
                model.message?.let {
                    Surface(Modifier.widthIn(max = 600.dp).fillMaxWidth(),
                        shape = MaterialTheme.shapes.large, color = colors.secondaryContainer) {
                        Text(it, Modifier.padding(16.dp).semantics { liveRegion = LiveRegionMode.Polite })
                    }
                }
            }
            items(model.devices, key = { it.key }) { device ->
                Surface(Modifier.widthIn(max = 600.dp).fillMaxWidth(),
                    color = colors.surfaceContainer, shape = RoundedCornerShape(28.dp)) {
                    Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(device.name, Modifier.weight(1f), style = type.titleLarge,
                                fontWeight = FontWeight.Bold)
                            TextButton(onClick = { editing = device }, enabled = enabled) { Text("编辑") }
                        }
                        val details = when (val route = device.route) {
                            is Route.Local -> "局域网直发  ·  ${route.mac}"
                            is Route.Bridge -> {
                                val mode = when {
                                    route.certificateOnly -> "mTLS"
                                    route.tls.client != null -> "mTLS + 令牌"
                                    else -> "桥接"
                                }
                                "$mode  ·  ${route.deviceId}  ·  ${route.origin}"
                            }
                        }
                        Text(details, style = type.bodyMedium, color = colors.onSurfaceVariant)
                        Spacer(Modifier.height(4.dp))
                        Button(onClick = { model.wake(device) }, enabled = enabled,
                            modifier = Modifier.fillMaxWidth().heightIn(min = 52.dp)) {
                            PowerMark(Modifier.size(20.dp))
                            Spacer(Modifier.width(8.dp))
                            Text(if (model.working == device.key) "正在发送…" else "唤醒",
                                style = type.titleMedium)
                        }
                    }
                }
            }
        }
    }
    if (adding || editing != null) {
        DeviceEditor(editing, model::save, model::remove) {
            adding = false
            editing = null
        }
    }
    model.needsToken?.let { device ->
        TokenPrompt((device.route as Route.Bridge).origin, model::dismissToken) {
            model.wake(device, it)
        }
    }
}
