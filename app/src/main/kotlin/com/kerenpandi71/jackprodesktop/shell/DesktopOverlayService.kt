package com.kerenpandi71.jackprodesktop.shell

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.DisplayMetrics
import android.view.Gravity
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import com.kerenpandi71.jackprodesktop.DesktopSessionService
import com.kerenpandi71.jackprodesktop.MainActivity
import com.kerenpandi71.jackprodesktop.core.HiddenApi
import com.kerenpandi71.jackprodesktop.core.SessionState

/**
 * Fullscreen desktop host (Dextop recipe): an opaque accessibility overlay
 * that covers the whole screen, including the system's own "Overlay #N"
 * mini window, with a SurfaceView into which the overlay display is mirrored.
 * Touches on the SurfaceView are mapped to display coordinates and injected
 * into that display.
 */
class DesktopOverlayService : AccessibilityService(), SurfaceHolder.Callback {

    companion object {
        var instance: DesktopOverlayService? = null
            private set
        var shown: Boolean = false
            private set
    }

    private var root: FrameLayout? = null
    private var surfaceView: SurfaceView? = null
    private var status: TextView? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private val tracker = TouchTracker()
    private val wm: WindowManager
        get() = getSystemService(WINDOW_SERVICE) as WindowManager

    override fun onServiceConnected() {
        super.onServiceConnected()
        HiddenApi.ensure()
        instance = this
    }

    override fun onUnbind(intent: Intent?): Boolean {
        hideOverlay()
        if (instance === this) instance = null
        return super.onUnbind(intent)
    }

    override fun onDestroy() {
        hideOverlay()
        if (instance === this) instance = null
        super.onDestroy()
    }

    override fun onAccessibilityEvent(event: android.view.accessibility.AccessibilityEvent?) {}

    override fun onInterrupt() {}

    private fun screenSize(): Pair<Int, Int> {
        return if (Build.VERSION.SDK_INT >= 30) {
            val b = wm.maximumWindowMetrics.bounds
            b.width() to b.height()
        } else {
            val m = DisplayMetrics()
            @Suppress("DEPRECATION")
            wm.defaultDisplay.getRealMetrics(m)
            m.widthPixels to m.heightPixels
        }
    }

    fun showOverlay() {
        if (shown || root != null) return
        val frame = FrameLayout(this)
        frame.setBackgroundColor(Color.BLACK)
        // Swallow every touch that is not on the desktop: nothing may fall
        // through to the hidden system overlay window underneath.
        frame.isClickable = true
        frame.setOnTouchListener { _, _ -> true }

        // Size the surface to the desktop's aspect ratio, centered, so the
        // mirror fills it exactly and touch mapping needs no letterbox math.
        val (sw, sh) = screenSize()
        val dw = SessionState.width.coerceAtLeast(1)
        val dh = SessionState.height.coerceAtLeast(1)
        val scale = minOf(sw.toFloat() / dw, sh.toFloat() / dh)
        val vw = (dw * scale).toInt().coerceAtLeast(1)
        val vh = (dh * scale).toInt().coerceAtLeast(1)

        val surface = SurfaceView(this)
        surface.holder.setFormat(PixelFormat.OPAQUE)
        surface.holder.addCallback(this)
        surface.setOnTouchListener { _, ev ->
            if (ev.actionMasked == MotionEvent.ACTION_DOWN && Build.VERSION.SDK_INT >= 30) {
                surface.requestUnbufferedDispatch(ev)
            }
            handleTouch(ev)
            true
        }
        frame.addView(surface, FrameLayout.LayoutParams(vw, vh, Gravity.CENTER))

        status = TextView(this).apply {
            text = "Menghubungkan desktop…"
            setTextColor(Color.WHITE)
            textSize = 15f
        }
        frame.addView(status, FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER
        ))

        val bar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            background = GradientDrawable().apply {
                setColor(Color.argb(150, 0, 0, 0))
                cornerRadius = dp(18).toFloat()
            }
            setPadding(dp(4), dp(2), dp(4), dp(2))
        }
        fun button(label: String, action: () -> Unit) = TextView(this).apply {
            text = label
            textSize = 14f
            setTextColor(Color.WHITE)
            setPadding(dp(12), dp(8), dp(12), dp(8))
            isClickable = true
            setOnClickListener { action() }
            bar.addView(this)
        }
        button("◀") { Thread { SessionState.injector?.back() }.start() }
        button("●") { SessionState.goHome() }
        button("✕ Keluar") { exitDesktop() }
        frame.addView(bar, FrameLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
            Gravity.TOP or Gravity.END
        ).apply { topMargin = dp(14); marginEnd = dp(14) })

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS or
                WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED or
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON,
            PixelFormat.OPAQUE
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            if (Build.VERSION.SDK_INT >= 30) {
                fitInsetsTypes = 0
                setFitInsetsIgnoringVisibility(true)
            }
        }

        wm.addView(frame, params)
        root = frame
        surfaceView = surface
        shown = true
    }

    fun hideOverlay() {
        val frame = root ?: return
        shown = false
        root = null
        surfaceView = null
        status = null
        SessionState.releaseMirror()
        runCatching { wm.removeView(frame) }
    }

    /** Stops the whole session and returns to the JackPro menu. */
    private fun exitDesktop() {
        hideOverlay()
        SessionState.stop(applicationContext)
        runCatching { stopService(Intent(this, DesktopSessionService::class.java)) }
        mainHandler.postDelayed({
            runCatching {
                startActivity(Intent(this, MainActivity::class.java).addFlags(
                    Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                ))
            }
        }, 400)
    }

    override fun surfaceCreated(holder: SurfaceHolder) {}

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        val ok = SessionState.onSurfaceChanged(surfaceView, width, height)
        status?.let {
            if (ok) it.visibility = View.GONE
            else {
                it.visibility = View.VISIBLE
                it.text = "Mirror gagal. Buka Diagnostik di aplikasi untuk detail."
            }
        }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        SessionState.releaseMirror()
    }

    private fun handleTouch(ev: MotionEvent): Boolean {
        val injector = SessionState.injector ?: return false
        if (!SessionState.active) return false
        val sv = surfaceView ?: return false
        val svw = sv.width.toFloat().coerceAtLeast(1f)
        val svh = sv.height.toFloat().coerceAtLeast(1f)
        val dx = (ev.x / svw * SessionState.width).coerceIn(0f, SessionState.width - 1f)
        val dy = (ev.y / svh * SessionState.height).coerceIn(0f, SessionState.height - 1f)
        val direct = injector.directAvailable()
        if (direct) {
            forwardTouch(ev, svw, svh)
            return true
        }
        when (ev.actionMasked) {
            MotionEvent.ACTION_DOWN -> tracker.begin(dx, dy)
            MotionEvent.ACTION_MOVE -> tracker.move(dx, dy)
            MotionEvent.ACTION_UP -> {
                val g = tracker.end(dx, dy)
                Thread {
                    if (g.tapped) injector.tap(g.x0, g.y0)
                    else injector.swipe(g.x0, g.y0, g.x1, g.y1, 250)
                }.start()
            }
        }
        return true
    }

    /** Scales the whole event (all pointers, multitouch included) into display space. */
    private fun forwardTouch(ev: MotionEvent, svw: Float, svh: Float) {
        val injector = SessionState.injector ?: return
        val mapped = MotionEvent.obtain(ev)
        val m = android.graphics.Matrix()
        m.setScale(SessionState.width / svw, SessionState.height / svh)
        mapped.transform(m)
        injector.injectMotion(mapped)
        mapped.recycle()
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    class TouchTracker {
        var x0 = 0f; var y0 = 0f
        var x1 = 0f; var y1 = 0f
        private var maxDist = 0f
        private var started = false

        fun begin(x: Float, y: Float) {
            x0 = x; y0 = y; x1 = x; y1 = y
            maxDist = 0f
            started = true
        }

        fun move(x: Float, y: Float) {
            if (!started) return
            x1 = x; y1 = y
            val d = kotlin.math.hypot((x - x0).toDouble(), (y - y0).toDouble()).toFloat()
            if (d > maxDist) maxDist = d
        }

        fun end(x: Float, y: Float): TrackerResult {
            move(x, y)
            started = false
            return TrackerResult(tapped = maxDist < 14f, x0, y0, x1, y1)
        }
    }

    data class TrackerResult(val tapped: Boolean, val x0: Float, val y0: Float, val x1: Float, val y1: Float)
}
