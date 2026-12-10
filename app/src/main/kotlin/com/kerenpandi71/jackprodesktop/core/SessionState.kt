package com.kerenpandi71.jackprodesktop.core

import android.app.ActivityOptions
import android.content.Context
import android.content.Intent
import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.view.Display
import android.view.Surface
import android.view.SurfaceView
import android.widget.Toast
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
        HiddenApi.ensure()
        stop(context, clearDisplay = false)
        this.width = width
        this.height = height
        this.density = density
        appContext = context.applicationContext
        val appCtx = context.applicationContext
        val main = Handler(Looper.getMainLooper())
        Thread {
            // Remove a previous session's display before asking for a new one.
            OverlayDisplay.clear(appCtx)
            SystemClockSleep(300)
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
            OperationLog.i("SessionState", "overlay display muncul: id=$launchedDisplayId")
            val homeErr = launchHomeActivity(appCtx, launchedDisplayId)
            injector = InputInjector(launchedDisplayId).also { it.setup() }
            // The fullscreen host lives in the accessibility service: turn it on
            // through Shizuku instead of sending the user to Settings.
            if (DesktopOverlayService.instance == null) {
                enableOverlayService(appCtx)
                repeat(40) {
                    if (DesktopOverlayService.instance != null) return@repeat
                    try { Thread.sleep(100) } catch (_: InterruptedException) {}
                }
            }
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

    private fun enableOverlayService(context: Context) {
        val comp = "${context.packageName}/${DesktopOverlayService::class.java.name}"
        val rc = ShizukuShell.exec(
            "cur=\$(settings get secure enabled_accessibility_services); " +
                "case \"\$cur\" in *\"$comp\"*) ;; " +
                "null|\"\") settings put secure enabled_accessibility_services $comp ;; " +
                "*) settings put secure enabled_accessibility_services \"\$cur:$comp\" ;; esac; " +
                "settings put secure accessibility_enabled 1"
        )
        OperationLog.i("SessionState", "aktifkan overlay aksesibilitas rc=$rc")
    }

    private fun launchHomeActivity(context: Context, displayId: Int): String? {
        // Shell first: the overlay display is system-owned, and an implicit
        // SECONDARY_HOME start from the app can open a chooser or be refused.
        val rc0 = ShizukuShell.exec(
            "am start --display $displayId -a android.intent.action.MAIN " +
                "-c android.intent.category.SECONDARY_HOME -f 0x10000000"
        )
        if (rc0 == 0) {
            OperationLog.i("SessionState", "SECONDARY_HOME via Shizuku OK display=$displayId")
            return null
        }
        val intent = Intent(Intent.ACTION_MAIN)
            .addCategory(Intent.CATEGORY_SECONDARY_HOME)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        return try {
            val opts = ActivityOptions.makeBasic()
            opts.setLaunchDisplayId(displayId)
            context.startActivity(intent, opts.toBundle())
            OperationLog.i("SessionState", "SECONDARY_HOME diluncurkan ke display $displayId")
            null
        } catch (t: Throwable) {
            OperationLog.w("SessionState", "startActivity SECONDARY_HOME gagal: ${t.message}")
            val rc = ShizukuShell.exec(
                "am start --display $displayId -a android.intent.action.MAIN " +
                    "-c android.intent.category.SECONDARY_HOME"
            )
            if (rc == 0) {
                OperationLog.i("SessionState", "SECONDARY_HOME via Shizuku OK display=$displayId")
                null
            } else {
                val rc2 = ShizukuShell.exec(
                    "am start --display $displayId -a android.intent.action.MAIN " +
                        "-c android.intent.category.HOME"
                )
                if (rc2 == 0) {
                    OperationLog.i("SessionState", "HOME via Shizuku OK display=$displayId")
                    null
                } else {
                    OperationLog.e("SessionState", "Semua cara launch HOME gagal display=$displayId")
                    "Gagal meluncurkan launcher ke display $displayId"
                }
            }
        }
    }

    private fun toast(context: Context, message: String) {
        Toast.makeText(context, message, Toast.LENGTH_LONG).show()
    }

    /** (Re)builds the mirror for the host surface; content = the desktop display size. */
    fun onSurfaceChanged(host: SurfaceView?, width: Int, height: Int): Boolean {
        val surface = host?.holder?.surface ?: return false
        if (!surface.isValid || displayId < 0) return false
        val ctx = appContext ?: return false
        mirror?.release()
        OperationLog.i(
            "SessionState",
            "Membuat mirror display=$displayId host=${width}x$height konten=${this.width}x${this.height}"
        )
        mirror = MirrorBackend.attach(
            displayId, host, this.width, this.height, density, ctx.packageName
        )
        if (mirror == null) {
            OperationLog.e("SessionState", "Mirror gagal dibuat untuk display $displayId")
        }
        return mirror != null
    }

    fun releaseMirror() {
        mirror?.release()
        mirror = null
    }

    fun goHome() {
        val id = displayId
        if (id < 0) return
        Thread {
            ShizukuShell.exec(
                "am start --display $id -a android.intent.action.MAIN " +
                    "-c android.intent.category.SECONDARY_HOME -f 0x10000000"
            )
        }.start()
    }

    fun stop(context: Context, clearDisplay: Boolean = true) {
        OperationLog.i("SessionState", "stop sesi")
        DesktopOverlayService.instance?.hideOverlay()
        mirror?.release()
        mirror = null
        val ctx = context.applicationContext
        val goneId = displayId
        // Off the main thread: send the display's apps home first, then remove
        // the overlay display, so WM Shell never relayouts a task whose display
        // is already gone (SystemUI crash).
        if (clearDisplay) Thread {
            if (goneId >= 0) SystemClockSleep(300)
            OverlayDisplay.clear(ctx)
        }.start()
        displayId = -1
        injector = null
        appContext = null
        freeformLog = emptyList()
    }

    fun applyFreeform(): List<String> {
        freeformLog = AppLauncher.applyFreeformSettings()
        return freeformLog
    }

    private fun SystemClockSleep(ms: Long) {
        try { Thread.sleep(ms) } catch (_: InterruptedException) {}
    }
}
