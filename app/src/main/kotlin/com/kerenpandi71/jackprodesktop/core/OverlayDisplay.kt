package com.kerenpandi71.jackprodesktop.core

import android.content.Context

object OverlayDisplay {
    const val SETTING = "overlay_display_devices"
    private const val PREFS = "jackpro_overlay"
    private const val PREF_SPEC = "our_spec"

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun stored(context: Context): String? {
        val s = prefs(context).getString(PREF_SPEC, null)
        return if (s.isNullOrBlank()) null else s
    }

    private fun store(context: Context, spec: String?) {
        prefs(context).edit().putString(PREF_SPEC, spec).apply()
    }

    fun spec(width: Int, height: Int, density: Int, decorations: Boolean): String =
        buildString {
            append(width)
            append('x')
            append(height)
            append('/')
            append(density)
            if (decorations) append(",should_show_system_decorations")
        }

    fun request(
        context: Context,
        width: Int,
        height: Int,
        density: Int,
        decorations: Boolean = true
    ): String? {
        val spec = spec(width, height, density, decorations)
        val current = ShizukuShell.execOutput("settings get global $SETTING")
            ?.trim()
            .takeUnless { it.isNullOrEmpty() || it == "null" }
            ?: ""
        val kept = current.split(';').filter { it.isNotBlank() && it != stored(context) }
        val next = (kept + spec).joinToString(";")
        val rc = ShizukuShell.exec("settings put global $SETTING \"$next\"")
        if (rc == null || rc != 0) {
            OperationLog.e("OverlayDisplay", "settings put $SETTING gagal rc=$rc spec=$next")
            return "Gagal menulis $SETTING lewat Shizuku"
        }
        OperationLog.i("OverlayDisplay", "spec ditulis: $next")
        store(context, spec)
        return null
    }

    fun clear(context: Context) {
        val spec = stored(context) ?: return
        OperationLog.i("OverlayDisplay", "membersihkan spec: $spec")
        val current = ShizukuShell.execOutput("settings get global $SETTING")
            ?.trim()
            .takeUnless { it.isNullOrEmpty() || it == "null" }
        if (current == null) {
            store(context, null)
            return
        }
        val kept = current.split(';').filter { it.isNotBlank() && it != spec }
        if (kept.isEmpty()) {
            ShizukuShell.exec("settings delete global $SETTING")
        } else {
            ShizukuShell.exec("settings put global $SETTING \"${kept.joinToString(";")}\"")
        }
        store(context, null)
    }
}
