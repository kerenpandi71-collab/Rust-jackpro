package com.kerenpandi71.jackprodesktop.core

import android.app.ActivityOptions
import android.content.Context
import android.content.Intent
import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Display
import android.view.Surface
import android.widget.Toast
import com.kerenpandi71.jackprodesktop.shell.DesktopHomeActivity
import com.kerenpandi71.jackprodesktop.shell.DesktopOverlayService

object SessionState {

    var displayId: Int = -1
        private set
    var width: Int = 1280
    var height: Int = 720
    var density: Int = 120

    var injector: InputInjector? = null
        private set
    var mirror: MirrorBackend.Handle? = null
        private set
    var freeformLog: List<String> = emptyList()

    val launchedApps = mutableListOf<AppLauncher.Launchable>()

    val active: Boolean get() = displayId >= 0

    private var appContext: Context? = null

    fun startSession(
        context: Context,
        width: Int,
        height: Int,
        density: Int
    ): String? {
        if (!(ShizukuShell.binderAlive() && ShizukuShell.granted())) {
            return "Butuh Shizuku aktif + izin"
        }
        stop(context)
        this.width = width
        this.height = height
        this.density = density
        appContext = context.applicationContext
        val appCtx = context.applicationContext
        val main = Handler(Looper.getMainLooper())
        Thread {
            val before = appCtx.getSystemService(Context.DISPLAY_SERVICE)
                .let { it as DisplayManager }.displays.map { it.displayId }.toSet()
            var err = OverlayDisplay.request(appCtx, width, height, density)
            var found: Display? = null
            if (err == null) {
                found = pollOverlayDisplay(appCtx, before, 48)
                if (found == null) {
                    err = OverlayDisplay.request(appCtx, width, height, density, false)
                    if (err == null) found = pollOverlayDisplay(appCtx, before, 32)
                }
            }
            if (err != null) {
                OverlayDisplay.clear(appCtx)
                main.post { toast(appCtx, err) }
                return@Thread
            }
            val display = found
            if (display == null) {
                OverlayDisplay.clear(appCtx)
                main.post {
                    toast(appCtx, "Overlay display tidak muncul (perangkat mungkin tidak mendukung)")
                }
                return@Thread
            }
            displayId = display.displayId
            val launchedDisplayId = display.displayId
            val homeErr = launchHomeActivity(appCtx, launchedDisplayId)
            injector = InputInjector(launchedDisplayId).also { it.setup() }
            main.post {
                val overlay = DesktopOverlayService.instance
                if (overlay != null) {
                    overlay.showOverlay()
                } else {
                    toast(appCtx, "Aktifkan 'JackPro Overlay' di Pengaturan Aksesibilitas untuk layar penuh")
                }
                toast(
                    appContext ?: appCtx,
                    if (homeErr != null) homeErr
                    else "Sesi aktif: display $launchedDisplayId"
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

    fun onSurfaceChanged(surface: Surface?, width: Int, height: Int) {
        if (surface == null || !surface.isValid || displayId < 0) return
        val ctx = appContext ?: return
        val current = mirror
        if (current == null) {
            mirror = MirrorBackend.attach(
                displayId, surface, width, height, density, ctx.packageName
            )
            if (mirror == null) {
                Log.w("SessionState", "Mirror gagal dibuat untuk display $displayId")
            }
        } else {
            current.setSurface(surface)
        }
    }

    fun onAppLaunched(context: Context, app: AppLauncher.Launchable) {
        if (launchedApps.none { it.key == app.key }) {
            launchedApps.add(0, app)
            if (launchedApps.size > 8) launchedApps.removeAt(launchedApps.size - 1)
        }
    }

    fun stop(context: Context) {
        DesktopOverlayService.instance?.hideOverlay()
        mirror?.release()
        mirror = null
        OverlayDisplay.clear(context.applicationContext)
        displayId = -1
        injector = null
        appContext = null
        freeformLog = emptyList()
    }

    fun applyFreeform(): List<String> {
        freeformLog = AppLauncher.applyFreeformSettings()
        return freeformLog
    }
}
