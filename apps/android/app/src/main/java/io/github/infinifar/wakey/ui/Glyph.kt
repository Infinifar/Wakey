package io.github.infinifar.wakey.ui

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.*
import androidx.compose.material3.LocalContentColor
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.*
import androidx.compose.ui.graphics.drawscope.*
import androidx.compose.ui.graphics.vector.PathParser

/** Rounded strokes on a 24dp grid. Labels are provided by each enclosing control. */
enum class Symbol(val path: String) {
    Power("M12 2 V11 M6.1 5.5 A9 9 0 1 0 17.9 5.5"),
    Restart("M12 3 A9 9 0 1 1 4 8 M12 3 L15 0.9 M12 3 L15 6.5"),
    Sleep("M19 17 A9 9 0 0 1 8 4 A9 9 0 1 0 19 17 Z M14 4 H19 L14 10 H19"),
    Plus("M12 5 V19 M5 12 H19"),
    Settings("M3 7 H7 M12 7 H21 M3 17 H12 M17 17 H21 M12 7 A2.5 2.5 0 1 1 7 7 A2.5 2.5 0 1 1 12 7 M17 17 A2.5 2.5 0 1 1 12 17 A2.5 2.5 0 1 1 17 17"),
    Monitor("M4 4 H20 Q22 4 22 6 V16 H2 V6 Q2 4 4 4 Z M12 16 V20 M8 20 H16"),
    Dots("M4 12 h.2 M12 12 h.2 M20 12 h.2"),
    Wifi("M2 8 Q12 0 22 8 M5.5 12 Q12 6 18.5 12 M9 16 Q12 13 15 16 M12 19 V19.4"),
    NoWifi("M2 3 L21 22 M2 8 L4 6.6 M9 4.5 Q15 3 22 8 M5.5 12 Q7 10.5 8 10 M14 9.4 Q16 10 18.5 12 M9 16 Q11 14 13 15 M12 19 V19.4"),
    Help("M22 12 A10 10 0 1 1 2 12 A10 10 0 1 1 22 12 M9 9 A3 3 0 1 1 13.5 11.6 Q12 12.5 12 14 M12 17 V17.3"),
    Discover("M21 12 A9 9 0 1 1 12 3 M17 12 A5 5 0 1 1 12 7 M12 12 L20 4 M12 12 h.15"),
    Switch("M3 8 H20 L16 4 M21 16 H4 L8 20"),
    Edit("M4 16 L16 4 Q17 3 18 4 L20 6 Q21 7 20 8 L8 20 L3 21 Z M14 6 L18 10 M13 20 H21"),
    Check("M2 12 H7 L10 4 L14 20 L17 12 H22"),
    Network("M9 2 H15 V8 H9 Z M12 8 V12 M5 16 V12 H19 V16 M2 16 H8 V22 H2 Z M16 16 H22 V22 H16 Z"),
    Lock("M5 10 H19 V21 H5 Z M8 10 V7 A4 4 0 0 1 16 7 V10 M12 15 V16"),
}

@Composable
fun Glyph(icon: Symbol, modifier: Modifier, color: Color = LocalContentColor.current) {
    val path = remember(icon) { PathParser().parsePathString(icon.path).toPath() }
    Canvas(modifier) {
        val width = when (icon) {
            Symbol.Power -> 2.6f
            Symbol.Dots -> 3.6f
            else -> 2.05f
        }
        scale(size.minDimension / 24f, pivot = androidx.compose.ui.geometry.Offset.Zero) {
            drawPath(path, color, style = Stroke(width, cap = StrokeCap.Round, join = StrokeJoin.Round))
        }
    }
}
