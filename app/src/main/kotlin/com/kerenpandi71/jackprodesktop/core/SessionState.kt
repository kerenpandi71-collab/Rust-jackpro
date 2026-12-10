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
            OperationLog.i("SessionState", "overlay display muncul: id=$launchedDisplayId")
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

    fun onSurfaceChanged(host: SurfaceView?, width: Int, height: Int) {
        val surface = host?.holder?.surface ?: return
        if (!surface.isValid || displayId < 0) return
        val ctx = appContext ?: return
        val current = mirror
        if (current == null) {
            OperationLog.i(
                "SessionState",
                "Membuat mirror display=$displayId host=${width}x$height konten=${width}x$height"
            )
            mirror = MirrorBackend.attach(
                displayId, host, width, height, density, ctx.packageName
            )
            if (mirror == null) {
                OperationLog.e("SessionState", "Mirror gagal dibuat untuk display $displayId")
            }
        } else {
            current.setSurface(surface)
        }
    }

    fun stop(context: Context) {
        OperationLog.i("SessionState", "stop sesi")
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
