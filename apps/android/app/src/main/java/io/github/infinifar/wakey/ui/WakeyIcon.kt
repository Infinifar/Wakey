package io.github.infinifar.wakey.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.res.colorResource
import androidx.compose.ui.res.painterResource
import io.github.infinifar.wakey.R

@Composable
internal fun WakeyIcon(dynamic: Boolean, modifier: Modifier = Modifier) {
    Box(modifier.clip(CircleShape)) {
        // Adaptive icons expose the central 72 dp of their 108 dp layers.
        val layer = Modifier.matchParentSize().scale(1.5f)
        if (dynamic) {
            Image(painterResource(R.drawable.ic_mono), null, layer.background(colorResource(R.color.icon_surface)))
        } else {
            Image(painterResource(R.drawable.ic_wink_background), null, layer)
            Image(painterResource(R.drawable.ic_mascot), null, layer)
        }
    }
}
