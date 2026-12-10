package com.kerenpandi71.jackprodesktop.core

import android.app.ActivityOptions
import android.app.Presentation
import android.content.Context
import android.content.Intent
import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.util.DisplayMetrics
import android.util.Log
import android.view.Display
import android.view.Surface
import android.widget.Toast
import com.kerenpandi71.jackprodesktop.shell.DesktopHomeActivity
import com.kerenpandi71.jackprodesktop.shell.DesktopShell

enum class SessionMode { PHONE, EXTERNAL, OVERLAY }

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
    var mirror: MirrorBackend.Handle? = null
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
        val vd = try {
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

    fun onSurfaceChanged(surface: Surface?) {
        if (surface == null || !surface.isValid) return
        when (mode) {
            SessionMode.PHONE -> virtualDisplay?.setSurface(surface)
            SessionMode.OVERLAY -> mirror?.setSurface(surface)
            else -> {}
        }
    }

    fun startOverlay(
        context: Context,
        surface: Surface,
        width: Int,
        height: Int,
        density: Int
    ): String? {
        if (!(ShizukuShell.binderAlive() && ShizukuShell.granted())) {
            return "Mode Dextop butuh Shizuku aktif + izin"
        }
        stop(context)
        mode = SessionMode.OVERLAY
        this.width = width
        this.height = height
        this.density = density
        val appContext = context.applicationContext
        val main = Handler(Looper.getMainLooper())
        Thread {
            val before = appContext.getSystemService(Context.DISPLAY_SERVICE)
                .let { it as DisplayManager }.displays.map { it.displayId }.toSet()
            var err = OverlayDisplay.request(appContext, width, height, density)
            var found: Display? = null
            if (err == null) {
                found = pollOverlayDisplay(appContext, before, 48)
                if (found == null) {
                    err = OverlayDisplay.request(appContext, width, height, density, false)
                    if (err == null) found = pollOverlayDisplay(appContext, before, 32)
                }
            }
            if (err != null) {
                OverlayDisplay.clear(appContext)
                main.post { toast(appContext, err) }
                return@Thread
            }
            val display = found
            if (display == null) {
                OverlayDisplay.clear(appContext)
                main.post {
                    toast(appContext, "Overlay display tidak muncul (perangkat mungkin tidak mendukung)")
                }
                return@Thread
            }
            displayId = display.displayId
            val launchedDisplayId = display.displayId
            val homeErr = launchHomeActivity(appContext, launchedDisplayId)
            injector = InputInjector(launchedDisplayId).also { it.setup() }
            val mirror = MirrorBackend.attach(
                launchedDisplayId, surface, width, height, density, appContext.packageName
            )
            main.post {
                this.mirror = mirror
                val mirrorNote = if (mirror == null) {
                    "Mirror ke preview tidak didukung (desktop tetap jalan)"
                } else {
                    "Mirror aktif"
                }
                toast(
                    appContext,
                    if (homeErr != null) homeErr
                    else "Sesi Dextop aktif: display $launchedDisplayId\n$mirrorNote"
                )
            }
        }.start()
        return null
    }

    private fun pollOverlayDisplay(context: Context, before: Set<Int>, tries: Int): Display? {
        val dm = context.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
        repeat(tries) {
            val candidates = dm.displays.filter { it.displayId !in before }
            val found = candidates.firstOrNull { d ->
                runCatching {
                    Display::class.java.getMethod("getType").invoke(d) as Int == 4
                }.getOrDefault(false)
            } ?: candidates.firstOrNull()
            if (found != null) return found
            try {
                Thread.sleep(250)
            } catch (t: InterruptedException) {
                return null
            }
        }
        return null
    }

    private fun launchHomeActivity(context: Context, displayId: Int): String? {
        val intent = Intent(context, DesktopHomeActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return try {
            val opts = ActivityOptions.makeBasic()
            opts.setLaunchDisplayId(displayId)
            context.startActivity(intent, opts.toBundle())
            null
        } catch (t: Throwable) {
            val rc = ShizukuShell.exec(
                "am start --display $displayId -n ${context.packageName}/.shell.DesktopHomeActivity " +
                    "-a android.intent.action.MAIN -c android.intent.category.SECONDARY_HOME"
            )
            if (rc == 0) null else "Gagal meluncurkan desktop ke display $displayId: ${t.message}"
        }
    }

    private fun toast(context: Context, message: String) {
        Toast.makeText(context, message, Toast.LENGTH_LONG).show()
    }

    fun onAppLaunched(context: Context, app: AppLauncher.Launchable) {
        if (launchedApps.none { it.key == app.key }) {
            launchedApps.add(0, app)
            if (launchedApps.size > 8) launchedApps.removeAt(launchedApps.size - 1)
        }
        shell?.refreshTaskbarApps(launchedApps)
    }

    fun stop(context: Context) {
        shell?.dismiss()
        shell = null
        mirror?.release()
        mirror = null
        if (mode == SessionMode.OVERLAY) OverlayDisplay.clear(context.applicationContext)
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
