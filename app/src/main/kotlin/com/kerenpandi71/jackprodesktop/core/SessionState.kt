package com.kerenpandi71.jackprodesktop.core

import android.app.Presentation
import android.content.Context
import android.hardware.display.DisplayManager
import android.util.DisplayMetrics
import android.util.Log
import android.view.Display
import android.view.Surface
import com.kerenpandi71.jackprodesktop.shell.DesktopShell

enum class SessionMode { PHONE, EXTERNAL }

object SessionState {

    var mode: SessionMode = SessionMode.PHONE
    var displayId: Int = -1
        private set
    var width: Int = 1600
    var height: Int = 900
    var density: Int = 160
    var followPhoneScreen: Boolean = false

    var virtualDisplay: android.hardware.display.VirtualDisplay? = null
        private set
    var shell: DesktopShell? = null
        private set
    var injector: InputInjector? = null
        private set
    var freeformLog: List<String> = emptyList()

    val launchedApps = mutableListOf<AppLauncher.Launchable>()

    val active: Boolean get() = displayId >= 0 && shell != null

    fun startPhone(
        context: Context,
        surface: Surface,
        width: Int,
        height: Int,
        density: Int
    ): String? {
        stop(context)
        mode = SessionMode.PHONE
        this.width = width
        this.height = height
        this.density = density
        val dm = context.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        val vd: android.hardware.display.VirtualDisplay? = try {
            try {
                dm.createVirtualDisplay(
                    "jackpro-desktop",
                    width, height, density,
                    surface,
                    1
                )
            } catch (t: Throwable) {
                Log.i("SessionState", "Public display ditolak (${t.message}), pakai private")
                dm.createVirtualDisplay(
                    "jackpro-desktop",
                    width, height, density,
                    surface,
                    0
                )
            }
        } catch (t: Throwable) {
            Log.w("SessionState", "createVirtualDisplay gagal: ${t.message}")
            null
        } ?: return "Gagal membuat virtual display"
        virtualDisplay = vd
        displayId = vd.display.displayId
        val err = showShell(context, vd.display)
        if (err != null) {
            stop(context)
            return err
        }
        injector = InputInjector(displayId).also { it.setup() }
        return null
    }

    fun startExternal(context: Context): String? {
        stop(context)
        mode = SessionMode.EXTERNAL
        val dm = context.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        val external = dm.displays.firstOrNull { it.displayId != Display.DEFAULT_DISPLAY }
            ?: return "Tidak ada layar luar terhubung (HDMI/DisplayPort/Wireless)"
        displayId = external.displayId
        val metrics = DisplayMetrics()
        @Suppress("DEPRECATION")
        external.getRealMetrics(metrics)
        width = metrics.widthPixels
        height = metrics.heightPixels
        density = metrics.densityDpi
        val err = showShell(context, external)
        if (err != null) {
            stop(context)
            return err
        }
        injector = InputInjector(displayId).also { it.setup() }
        return null
    }

    private fun showShell(context: Context, display: Display): String? {
        val newShell = try {
            DesktopShell(context, display, object : DesktopShell.Callbacks {
                override fun onAppLaunched(app: AppLauncher.Launchable) {
                    if (launchedApps.none { it.key == app.key }) {
                        launchedApps.add(0, app)
                        if (launchedApps.size > 8) launchedApps.removeAt(launchedApps.size - 1)
                    }
                    this@SessionState.shell?.refreshTaskbarApps(launchedApps)
                }

                override fun onInjectorRequest(): InputInjector? = injector
            })
        } catch (t: Throwable) {
            Log.w("SessionState", "Shell gagal dibuat: ${t.message}")
            return "Shell desktop gagal: ${t.message}"
        }
        try {
            newShell.show()
        } catch (t: Throwable) {
            Log.w("SessionState", "Shell.show gagal: ${t.message}")
            return "Shell gagal tampil: ${t.message}"
        }
        shell = newShell
        return null
    }

    fun onSurfaceChanged(surface: Surface?) {
        if (surface == null || !surface.isValid) return
        if (mode == SessionMode.PHONE) virtualDisplay?.setSurface(surface)
    }

    fun stop(context: Context) {
        shell?.dismiss()
        shell = null
        virtualDisplay?.release()
        virtualDisplay = null
        displayId = -1
        injector = null
        freeformLog = emptyList()
    }

    fun applyFreeform(): List<String> {
        freeformLog = AppLauncher.applyFreeformSettings()
        return freeformLog
    }
}
