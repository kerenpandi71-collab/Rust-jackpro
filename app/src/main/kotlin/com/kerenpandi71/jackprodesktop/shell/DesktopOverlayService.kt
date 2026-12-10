package com.kerenpandi71.jackprodesktop.shell

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.TextView
import com.kerenpandi71.jackprodesktop.core.SessionState

class DesktopOverlayService : AccessibilityService(), SurfaceHolder.Callback {

    companion object {
        var instance: DesktopOverlayService? = null
            private set
        var shown: Boolean = false
            private set
    }

    private var root: FrameLayout? = null
    private var surfaceView: SurfaceView? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private val tracker = TouchTracker()
    private val wm: WindowManager
        get() = getSystemService(WINDOW_SERVICE) as WindowManager

    override fun onServiceConnected() {
        super.onServiceConnected()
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

    fun showOverlay() {
        if (shown || root != null) return
        val frame = FrameLayout(this)

        val surface = SurfaceView(this)
        surface.holder.addCallback(this)
        frame.addView(
            surface,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        val touch = View(this).apply {
            setBackgroundColor(Color.TRANSPARENT)
            setOnTouchListener { _, ev ->
                handleTouch(ev)
                true
            }
        }
        frame.addView(
            touch,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        val exit = TextView(this).apply {
            text = "✕ Keluar"
            textSize = 14f
            setTextColor(Color.WHITE)
            setPadding(dp(14), dp(8), dp(14), dp(8))
            background = GradientDrawable().apply {
                setColor(Color.argb(150, 0, 0, 0))
                cornerRadius = dp(14).toFloat()
            }
        }
        frame.addView(
            exit,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply {
                gravity = Gravity.TOP or Gravity.END
                topMargin = dp(14)
                marginEnd = dp(14)
            }
        )
        exit.setOnClickListener { hideOverlay() }

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_INSET_DECOR or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS or
                WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED or
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            if (Build.VERSION.SDK_INT >= 30) fitInsetsTypes = 0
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
        runCatching { wm.removeView(frame) }
        mainHandler.post { restoreSurface?.invoke() }
    }

    override fun surfaceCreated(holder: SurfaceHolder) {}

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        SessionState.onSurfaceChanged(holder.surface, width, height)
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {}

    private fun handleTouch(ev: MotionEvent): Boolean {
        val injector = SessionState.injector ?: return false
        if (!SessionState.active) return false
        val sv = surfaceView ?: return false
        val loc = IntArray(2)
        sv.getLocationOnScreen(loc)
        val svw = sv.width.toFloat().coerceAtLeast(1f)
        val svh = sv.height.toFloat().coerceAtLeast(1f)
        val dx = (ev.x - loc[0]) / svw * SessionState.width
        val dy = (ev.y - loc[1]) / svh * SessionState.height
        val inside = dx >= 0 && dy >= 0 && dx < SessionState.width && dy < SessionState.height
        if (!inside) return false
        val direct = injector.directAvailable()
        when (ev.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                tracker.begin(dx, dy)
                if (direct) forwardTouch(ev, dx, dy)
            }
            MotionEvent.ACTION_MOVE -> {
                tracker.move(dx, dy)
                if (direct) forwardTouch(ev, dx, dy)
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val gesture = tracker.end(dx, dy)
                if (direct) {
                    forwardTouch(ev, dx, dy)
                } else {
                    if (gesture.tapped) injector.tap(gesture.x0, gesture.y0)
                    else injector.swipe(gesture.x0, gesture.y0, gesture.x1, gesture.y1, 250)
                }
            }
        }
        return true
    }

    private fun forwardTouch(ev: MotionEvent, dx: Float, dy: Float) {
        val injector = SessionState.injector ?: return
        val mapped = MotionEvent.obtainNoHistory(ev)
        mapped.offsetLocation(dx - ev.x, dy - ev.y)
        if (!injector.injectMotion(mapped)) {
            mapped.recycle()
            return
        }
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
