package io.github.infinifar.wakey.ui

import io.github.infinifar.wakey.R
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.*
import androidx.compose.ui.draw.*
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.*
import androidx.compose.ui.res.*
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.*
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.*
import androidx.compose.ui.unit.*
import io.github.infinifar.wakey.core.*
import io.github.infinifar.wakey.discovery.NetworkInfo
import kotlin.math.*

enum class Action { Add, Settings, Wake, Switch, Discover, Edit, Check, Help }

private val flower = GenericShape { size: Size, _ ->
    for (degree in 0..360) {
        val a = degree * PI / 180
        val radius = size.minDimension * (.475 + .022 * cos(12 * a))
        val x = (size.width / 2 + radius * cos(a)).toFloat()
        val y = (size.height / 2 + radius * sin(a)).toFloat()
        if (degree == 0) moveTo(x,y) else lineTo(x,y)
    }
    close()
}

@Composable
private fun Header(enabled: Boolean, act: (Action) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Image(painterResource(R.drawable.ic_mascot), null, Modifier.size(42.dp).clip(CircleShape)
            .background(colorResource(R.color.icon_mint)).scale(1.36f))
        Text("Wakey", Modifier.weight(1f).padding(start = 10.dp), fontWeight = FontWeight.Bold,
            fontSize = 25.sp, letterSpacing = (-1).sp)
        listOf(Triple(Action.Settings, Symbol.Settings, R.string.settings),
               Triple(Action.Add, Symbol.Plus, R.string.no_device)).forEach { (action, icon, label) ->
            val description = stringResource(label)
            IconButton(onClick = { act(action) }, enabled = enabled,
                colors = if (action == Action.Add) IconButtonDefaults.filledTonalIconButtonColors()
                    else IconButtonDefaults.iconButtonColors(),
                modifier = Modifier.semantics { contentDescription = description }) {
                Glyph(icon, Modifier.size(25.dp))
            }
        }
    }
}

@Composable
private fun WakeButton(device: Device?, busy: Boolean, status: Int, act: (Action) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val turn by animateFloatAsState(if (busy) 45f else 0f, label = "send")
    val label = stringResource(when {
        device == null -> R.string.discover
        busy -> status
        else -> R.string.wake
    })
    Box(Modifier.padding(vertical = 16.dp).size(170.dp).semantics {
        role = Role.Button
        contentDescription = label
    }.clip(CircleShape).clickable(enabled = !busy) {
        act(if (device == null) Action.Discover else Action.Wake)
    }, contentAlignment = Alignment.Center) {
        Box(Modifier.fillMaxSize().rotate(turn).background(colors.primaryContainer, flower))
        Box(Modifier.size(140.dp).rotate(-turn).background(colors.primary, flower))
        CompositionLocalProvider(LocalContentColor provides colors.onPrimary) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                if (busy) CircularProgressIndicator(Modifier.size(38.dp), color = colors.onPrimary)
                else Glyph(if (device == null) Symbol.Discover else Symbol.Power, Modifier.size(44.dp))
                Text(label, Modifier.widthIn(max = 104.dp).padding(top = 4.dp).clearAndSetSemantics {},
                    style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold,
                    maxLines = 2, textAlign = TextAlign.Center, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
private fun Section(title: Int) {
    Text(stringResource(title), Modifier.padding(top = 22.dp, bottom = 12.dp),
        style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
}

@Composable
private fun SummaryCards(device: Device?, status: Int, enabled: Boolean, act: (Action) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val bridge = device?.route is Route.Bridge
    val ink = when (status) {
        R.string.timeout -> colors.error
        R.string.online, R.string.sent -> colors.primary
        else -> colors.onSurfaceVariant
    }
    Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        repeat(2) { index ->
            val selected = index == 0
            val title = if (selected) R.string.selected_device else if (bridge) R.string.bridge_status else R.string.status
            Surface(onClick = { act(if (selected) Action.Switch else Action.Help) }, enabled = enabled,
                shape = RoundedCornerShape(26.dp), color = colors.surfaceContainer,
                modifier = Modifier.weight(1f).fillMaxHeight().heightIn(min = 124.dp)) {
                Column(Modifier.padding(16.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Glyph(when {
                            selected -> Symbol.Monitor
                            status == R.string.timeout -> Symbol.NoWifi
                            else -> Symbol.Wifi
                        }, Modifier.size(28.dp), if (selected) colors.onSurface else ink)
                        Spacer(Modifier.weight(1f))
                        if (selected) Glyph(Symbol.Dots, Modifier.size(20.dp))
                        else Glyph(Symbol.Help, Modifier.size(20.dp), colors.onSurfaceVariant)
                    }
                    Spacer(Modifier.height(16.dp))
                    Spacer(Modifier.weight(1f))
                    Text(stringResource(title), color = colors.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
                    if (selected) {
                        Text(device?.name ?: stringResource(R.string.no_device),
                            style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold,
                            maxLines = 2, overflow = TextOverflow.Ellipsis)
                    } else {
                        Text(stringResource(status), Modifier.padding(top = 3.dp).clip(CircleShape)
                            .background(ink.copy(alpha = .13f)).padding(horizontal = 11.dp, vertical = 4.dp)
                            .semantics { liveRegion = LiveRegionMode.Polite },
                            color = ink, style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}

@Composable
private fun compact(threshold: Dp) = with(LocalDensity.current) {
    LocalWindowInfo.current.containerSize.width.toDp() < threshold
}

private val shortcuts = listOf(
    Triple(Action.Discover, Symbol.Discover, R.string.discover),
    Triple(Action.Switch, Symbol.Switch, R.string.switch_device),
    Triple(Action.Edit, Symbol.Edit, R.string.edit),
    Triple(Action.Check, Symbol.Check, R.string.check)
)

private val controls = listOf(
    Triple(Power.Shutdown, Symbol.Power, R.string.shutdown),
    Triple(Power.Restart, Symbol.Restart, R.string.restart),
    Triple(Power.Sleep, Symbol.Sleep, R.string.sleep),
    Triple(Power.Lock, Symbol.Lock, R.string.lock)
)

@Composable
private fun <T> ActionGrid(items: List<Triple<T, Symbol, Int>>, enabled: (T) -> Boolean, act: (T) -> Unit) {
    val measurer = rememberTextMeasurer()
    val style = MaterialTheme.typography.labelLarge
    val width = LocalWindowInfo.current.containerSize.width
    val cellWidth = with(LocalDensity.current) {
        // Two 20dp margins, three gaps and each tile's horizontal padding.
        (minOf(600.dp, width.toDp()) - 40.dp - 30.dp) / 4 - 6.dp
    }
    val labels = items.map { stringResource(it.third) }
    val availablePx = with(LocalDensity.current) { cellWidth.toPx() }
    val cols = if (LocalDensity.current.fontScale > 1.2f || compact(370.dp) ||
        labels.any { measurer.measure(it, style, softWrap = false).size.width > availablePx }) 2 else 4
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        items.chunked(cols).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.height(IntrinsicSize.Min)) {
                row.forEach { (action, icon, label) ->
                    val available = enabled(action)
                    Surface(onClick = { act(action) }, enabled = available, color = MaterialTheme.colorScheme.surfaceContainer,
                        shape = RoundedCornerShape(24.dp), modifier = Modifier.weight(1f).fillMaxHeight()
                            .heightIn(min = 80.dp).alpha(if (available) 1f else .46f)) {
                        Column(Modifier.padding(horizontal = 3.dp, vertical = 12.dp),
                            verticalArrangement = Arrangement.Center, horizontalAlignment = Alignment.CenterHorizontally) {
                            Glyph(icon, Modifier.size(26.dp))
                            Text(stringResource(label), Modifier.padding(top = 5.dp),
                                style = MaterialTheme.typography.labelLarge, textAlign = TextAlign.Center)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PairField(label: Int, value: String?) {
    Text(stringResource(label), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    Text(value?.ifBlank { "—" } ?: "—", style = MaterialTheme.typography.bodyLarge.copy(textDirection = TextDirection.Ltr),
        fontWeight = FontWeight.Medium)
}

@Composable
private fun NetworkDetails(route: Route?, net: NetworkInfo) {
    val colors = MaterialTheme.colorScheme
    val bridge = route as? Route.Bridge
    val local = route as? Route.Local
    Surface(shape = RoundedCornerShape(28.dp), color = colors.surfaceContainer) {
        Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Glyph(Symbol.Network, Modifier.size(26.dp))
                Spacer(Modifier.weight(1f))
                Surface(shape = CircleShape, color = colors.tertiaryContainer) {
                    Row(Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        Glyph(when (net.kind) {
                            R.string.vpn -> Symbol.Lock
                            R.string.offline -> Symbol.NoWifi
                            R.string.wired -> Symbol.Network
                            else -> Symbol.Wifi
                        }, Modifier.size(16.dp))
                        Text(if (net.kind == 0) "Wi-Fi" else stringResource(net.kind), Modifier.padding(start = 6.dp),
                            style = MaterialTheme.typography.labelMedium)
                    }
                }
            }
            val fields = listOf(R.string.source_ip to net.ip,
                if (bridge == null) R.string.dest_ip to local?.broadcast else R.string.device_id to bridge.deviceId,
                R.string.netmask to net.mask,
                if (bridge == null) R.string.target_mac to local?.mac else R.string.tls to
                    if (bridge.tls.client != null || bridge.needsClient) "mTLS" else "HTTPS")
            val dense = LocalDensity.current.fontScale > 1.15f ||
                compact(385.dp)
            fields.chunked(if (dense) 1 else 2).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    row.forEach { (key, value) -> Column(Modifier.weight(1f)) { PairField(key, value) } }
                }
            }
        }
    }
}

@Composable
fun Dashboard(device: Device?, status: Int, busy: Boolean, network: NetworkInfo, onControl: (Power) -> Unit, act: (Action) -> Unit) {
    Scaffold { insets ->
        Box(Modifier.fillMaxSize().padding(insets), contentAlignment = Alignment.TopCenter) {
            Column(Modifier.widthIn(max = 600.dp).fillMaxWidth().verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 12.dp)) {
                Header(!busy, act)
                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) { WakeButton(device, busy, status, act) }
                if (device == null) {
                    OutlinedButton({ act(Action.Add) }, Modifier.align(Alignment.CenterHorizontally)) {
                        Text(stringResource(R.string.manual))
                    }
                    Spacer(Modifier.height(16.dp))
                }
                SummaryCards(device, status, !busy, act)
                (device?.route as? Route.Bridge)?.let {
                    Text(stringResource(R.string.belongs) + "  ·  " + it.origin,
                        Modifier.padding(top = 10.dp, start = 4.dp), color = MaterialTheme.colorScheme.primary,
                        style = MaterialTheme.typography.labelLarge)
                }
                if ((device?.route as? Route.Bridge)?.powerEnabled == true) {
                    Section(R.string.power_controls)
                    ActionGrid(controls, { !busy }, onControl)
                }
                Section(R.string.quick_actions)
                ActionGrid(shortcuts, { !busy && (device != null || it == Action.Discover) }, act)
                Section(R.string.network)
                NetworkDetails(device?.route, network)
                Spacer(Modifier.height(20.dp))
            }
        }
    }
}
