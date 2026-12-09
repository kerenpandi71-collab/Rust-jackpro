package com.kerenpandi71.jackprodesktop.core

import android.app.ActivityOptions
import android.content.Context
import android.content.Intent
import android.os.Build
import android.util.Log

object AppLauncher {

    data class Launchable(
        val pkg: String,
        val activity: String,
        val label: String
    ) {
        val key: String get() = "$pkg/$activity"
    }

    fun launchables(context: Context): List<Launchable> {
        val pm = context.packageManager
        val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        return pm.queryIntentActivities(intent, 0)
            .mapNotNull { ri ->
                val ai = ri.activityInfo ?: return@mapNotNull null
                Launchable(
                    pkg = ai.packageName,
                    activity = ai.name,
                    label = ri.loadLabel(pm)?.toString() ?: ai.packageName
                )
            }
            .sortedBy { it.label.lowercase() }
    }

    fun launch(context: Context, displayId: Int, app: Launchable): String? {
        if (displayId < 0) return "Sesi belum aktif"
        val intent = Intent(Intent.ACTION_MAIN)
            .addCategory(Intent.CATEGORY_LAUNCHER)
            .setClassName(app.pkg, app.activity)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        try {
            val opts = ActivityOptions.makeBasic()
            opts.launchDisplayId = displayId
            context.startActivity(intent, opts.toBundle())
            return null
        } catch (t: Throwable) {
            Log.w("AppLauncher", "setLaunchDisplayId gagal: ${t.message}")
        }
        if (ShizukuShell.available()) {
            val rc = ShizukuShell.exec(
                "am start --display $displayId -n ${app.pkg}/${app.activity}"
            )
            if (rc != null && rc == 0) return null
            return "am start --display gagal (rc=$rc)"
        }
        return "Tidak bisa launch ke display $displayId (butuh Shizuku)"
    }

    fun applyFreeformSettings(): List<String> {
        val out = mutableListOf<String>()
        if (!ShizukuShell.available()) {
            out.add("Shizuku tidak tersedia: freeform & desktop mode dilewati")
            return out
        }
        val settings = listOf(
            "force_desktop_mode_on_external_displays" to "1",
            "enable_freeform_support" to "1"
        )
        for ((key, value) in settings) {
            val rc = ShizukuShell.exec("settings put global $key $value")
            val ok = rc != null && rc == 0
            out.add("settings put global $key = $value -> ${if (ok) "OK" else "GAGAL"}")
        }
        if (Build.VERSION.SDK_INT >= 34) {
            out.add("Catatan: Android 14+ kadang butuh restart app agar freeform aktif")
        }
        return out
    }
}
