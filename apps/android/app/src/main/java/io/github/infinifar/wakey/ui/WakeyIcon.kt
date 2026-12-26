package io.github.infinifar.wakey.ui

import androidx.compose.foundation.Image
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.scale
import androidx.compose.ui.res.painterResource
import io.github.infinifar.wakey.R

@Composable
internal fun WakeyIcon(dynamic: Boolean, modifier: Modifier = Modifier) {
    val mark = if (dynamic) R.drawable.ic_mascot_dynamic else R.drawable.ic_mascot
    // Show the full 66 dp safe zone without the launcher's opaque mask.
    Image(painterResource(mark), null, modifier.scale(108f / 66f))
}
