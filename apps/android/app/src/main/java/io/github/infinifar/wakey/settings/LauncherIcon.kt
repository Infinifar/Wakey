package io.github.infinifar.wakey.settings

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DISABLED
import android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED
import android.content.pm.PackageManager.DONT_KILL_APP
import android.os.Build

// Keep the original launcher component name for existing home screen shortcuts.
private fun Context.launcher(dynamic: Boolean) =
    ComponentName(this, packageName + if (dynamic) ".DynamicLauncher" else ".MainActivity")

internal fun Context.dynamicIconEnabled(): Boolean =
    packageManager.getComponentEnabledSetting(launcher(true)) == COMPONENT_ENABLED_STATE_ENABLED

internal fun Context.selectLauncherIcon(dynamic: Boolean) {
    val next = launcher(dynamic)
    val previous = launcher(!dynamic)
    if (Build.VERSION.SDK_INT >= 33) {
        packageManager.setComponentEnabledSettings(listOf(
            PackageManager.ComponentEnabledSetting(next, COMPONENT_ENABLED_STATE_ENABLED, DONT_KILL_APP),
            PackageManager.ComponentEnabledSetting(previous, COMPONENT_ENABLED_STATE_DISABLED, DONT_KILL_APP)
        ))
    } else {
        // Android 12 lacks atomic switching. Keep a working launcher during both calls.
        packageManager.setComponentEnabledSetting(next, COMPONENT_ENABLED_STATE_ENABLED, DONT_KILL_APP)
        packageManager.setComponentEnabledSetting(previous, COMPONENT_ENABLED_STATE_DISABLED, DONT_KILL_APP)
    }
}
