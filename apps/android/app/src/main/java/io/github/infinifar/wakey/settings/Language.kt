package io.github.infinifar.wakey.settings

import android.app.Activity
import android.app.LocaleManager
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.LocaleList
import androidx.core.content.edit

internal val languageTags = "en zh-Hans zh-Hant ja ko es fr de pt it ru ar hi".split(" ")

fun Context.language(): String = if (Build.VERSION.SDK_INT >= 33) {
    val locales = getSystemService(LocaleManager::class.java).applicationLocales
    val tag = if (locales.isEmpty) null else locales[0].toLanguageTag()
    tag?.takeIf { it in languageTags }.orEmpty()
} else getSharedPreferences("devices", 0).getString("language", "").orEmpty()

fun Context.localized(): Context {
    if (Build.VERSION.SDK_INT >= 33 || language().isEmpty()) return this
    return createConfigurationContext(Configuration(resources.configuration).apply {
        setLocales(LocaleList.forLanguageTags(language()))
    })
}

fun Activity.changeLanguage(tag: String) {
    if (tag == language()) return
    if (Build.VERSION.SDK_INT >= 33) {
        getSystemService(LocaleManager::class.java).applicationLocales = LocaleList.forLanguageTags(tag)
    } else {
        getSharedPreferences("devices", 0).edit { putString("language", tag) }
        recreate()
    }
}
