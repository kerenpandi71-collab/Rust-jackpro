package com.kerenpandi71.jackprodesktop.shell

import android.app.Presentation
import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.DisplayMetrics
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.GridLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import com.kerenpandi71.jackprodesktop.core.AppLauncher
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class DesktopShell(
    outerContext: Context,
    display: android.view.Display,
    private val callbacks: Callbacks
) : Presentation(outerContext, display) {

    interface Callbacks {
        fun onAppLaunched(app: AppLauncher.Launchable)
        fun onInjectorRequest(): com.kerenpandi71.jackprodesktop.core.InputInjector?
    }

    private val handler = Handler(Looper.getMainLooper())
    private val clockFormat = SimpleDateFormat("HH:mm", Locale.getDefault())
    private val clockViews = mutableListOf<TextView>()
    private var taskbarApps: LinearLayout? = null
    private var launcherPanel: ScrollView? = null
    private val apps = AppLauncher.launchables(outerContext.applicationContext)

    private val clockTick = object : Runnable {
        override fun run() {
            val now = clockFormat.format(Date())
            for (v in clockViews) v.text = now
            handler.postDelayed(this, 1000)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = FrameLayout(context)
        root.addView(
            WallpaperView(context),
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        val clock = TextView(context).apply {
            text = clockFormat.format(Date())
            textSize = 52f
            setTextColor(Color.WHITE)
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            gravity = Gravity.CENTER
            setShadowLayer(6f, 0f, 2f, Color.argb(160, 0, 0, 0))
        }
        root.addView(
            clock,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(70); gravity = Gravity.TOP }
        )
        clockViews.add(clock)

        val dateView = TextView(context).apply {
            text = SimpleDateFormat("EEEE, d MMMM yyyy", Locale.getDefault()).format(Date())
            textSize = 16f
            setTextColor(Color.argb(210, 255, 255, 255))
            gravity = Gravity.CENTER
        }
        root.addView(
            dateView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(140); gravity = Gravity.TOP }
        )

        val grid = GridLayout(context).apply {
            columnCount = 5
            useDefaultMargins = true
        }
        for (app in apps) {
            grid.addView(appCell(app))
        }
        val scroll = ScrollView(context).apply {
            visibility = View.GONE
            background = GradientDrawable().apply {
                setColor(Color.argb(190, 18, 20, 30))
                cornerRadius = dp(18).toFloat()
            }
        }
        scroll.addView(grid)
        root.addView(
            scroll,
            FrameLayout.LayoutParams(dp(560), dp(420)).apply {
                gravity = Gravity.CENTER
            }
        )
        launcherPanel = scroll

        val taskbar = buildTaskbar()
        root.addView(
            taskbar,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                dp(56)
            ).apply { gravity = Gravity.BOTTOM }
        )

        setContentView(root)
    }

    private fun appCell(app: AppLauncher.Launchable): View {
        val cell = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(dp(8), dp(10), dp(8), dp(10))
            isClickable = true
            isFocusable = true
        }
        try {
            val icon = ImageView(context).apply {
                val d = context.packageManager.getApplicationIcon(app.pkg)
                setImageDrawable(d)
                background = GradientDrawable().apply {
                    setColor(Color.argb(70, 255, 255, 255))
                    cornerRadius = dp(14).toFloat()
                }
                setPadding(dp(6), dp(6), dp(6), dp(6))
            }
            cell.addView(
                icon,
                LinearLayout.LayoutParams(dp(52), dp(52))
            )
        } catch (t: Throwable) {
            val ph = View(context).apply { setBackgroundColor(Color.DKGRAY) }
            cell.addView(ph, LinearLayout.LayoutParams(dp(52), dp(52)))
        }
        val label = TextView(context).apply {
            text = app.label
            textSize = 12f
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            maxLines = 2
        }
        cell.addView(
            label,
            LinearLayout.LayoutParams(dp(96), ViewGroup.LayoutParams.WRAP_CONTENT)
        )
        cell.setOnClickListener {
            val err = AppLauncher.launch(context.applicationContext, display.displayId, app)
            if (err == null) callbacks.onAppLaunched(app)
            launcherPanel?.visibility = View.GONE
        }
        return cell
    }

    private fun taskButton(text: String, onClick: () -> Unit): TextView {
        return TextView(context).apply {
            this.text = text
            textSize = 15f
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            setPadding(dp(12), 0, dp(12), 0)
            background = GradientDrawable().apply {
                setColor(Color.argb(60, 255, 255, 255))
                cornerRadius = dp(12).toFloat()
            }
            setOnClickListener { onClick() }
        }
    }

    private fun buildTaskbar(): LinearLayout {
        val bar = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(8), dp(6), dp(8), dp(6))
            background = GradientDrawable().apply {
                setColor(Color.argb(210, 12, 14, 24))
            }
        }

        bar.addView(
            taskButton("\uD83D\uDD33") { toggleLauncher() },
            LinearLayout.LayoutParams(dp(52), dp(44))
        )
        bar.addView(
            taskButton("←") { callbacks.onInjectorRequest()?.back() },
            LinearLayout.LayoutParams(dp(44), dp(44))
        )
        bar.addView(
            taskButton("⌂") { callbacks.onInjectorRequest()?.home() },
            LinearLayout.LayoutParams(dp(44), dp(44))
        )
        bar.addView(
            taskButton("□") { callbacks.onInjectorRequest()?.recents() },
            LinearLayout.LayoutParams(dp(44), dp(44))
        )

        val appsRow = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        taskbarApps = appsRow
        bar.addView(
            HorizontalScrollHost(appsRow),
            LinearLayout.LayoutParams(0, dp(44), 1f)
        )

        val taskbarClock = taskButton(clockFormat.format(Date())) { }
        clockViews.add(taskbarClock)
        bar.addView(taskbarClock, LinearLayout.LayoutParams(dp(64), dp(44)))
        return bar
    }

    class HorizontalScrollHost(child: View) : android.widget.HorizontalScrollView(child.context) {
        init {
            isHorizontalScrollBarEnabled = false
            addView(
                child,
                android.widget.LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                    ViewGroup.LayoutParams.MATCH_PARENT
                )
            )
        }
    }

    fun toggleLauncher() {
        launcherPanel?.visibility = if (launcherPanel?.visibility == View.VISIBLE) {
            View.GONE
        } else {
            View.VISIBLE
        }
    }

    fun refreshTaskbarApps(running: List<AppLauncher.Launchable>) {
        val row = taskbarApps ?: return
        row.removeAllViews()
        for (app in running) {
            row.addView(
                taskButton(app.label.take(14)) {
                    AppLauncher.launch(context.applicationContext, display.displayId, app)
                },
                LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, dp(40)
                ).apply { rightMargin = dp(6) }
            )
        }
    }

    override fun onStart() {
        super.onStart()
        handler.post(clockTick)
    }

    override fun onStop() {
        super.onStop()
        handler.removeCallbacks(clockTick)
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    companion object {
        fun displayInfo(metrics: DisplayMetrics): String =
            "${metrics.widthPixels}x${metrics.heightPixels} @${metrics.densityDpi}dpi"
    }
}
