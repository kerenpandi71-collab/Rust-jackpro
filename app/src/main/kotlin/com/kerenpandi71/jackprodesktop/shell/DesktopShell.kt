package com.kerenpandi71.jackprodesktop.shell

import android.app.Presentation
import android.content.Context
import android.os.Bundle
import android.util.DisplayMetrics
import com.kerenpandi71.jackprodesktop.core.AppLauncher
import com.kerenpandi71.jackprodesktop.core.InputInjector

class DesktopShell(
    outerContext: Context,
    display: android.view.Display,
    private val callbacks: Callbacks
) : Presentation(outerContext, display) {

    interface Callbacks {
        fun onAppLaunched(app: AppLauncher.Launchable)
        fun onInjectorRequest(): InputInjector?
    }

    private var ui: DesktopUi? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val newUi = DesktopUi(context, display.displayId, object : DesktopUi.Callbacks {
            override fun onAppLaunched(app: AppLauncher.Launchable) {
                callbacks.onAppLaunched(app)
            }

            override fun onInjectorRequest(): InputInjector? = callbacks.onInjectorRequest()
        })
        setContentView(newUi.root)
        ui = newUi
    }

    override fun onStart() {
        super.onStart()
        ui?.start()
    }

    override fun onStop() {
        super.onStop()
        ui?.dispose()
    }

    fun toggleLauncher() {
        ui?.toggleLauncher()
    }

    fun refreshTaskbarApps(running: List<AppLauncher.Launchable>) {
        ui?.refreshTaskbarApps(running)
    }

    companion object {
        fun displayInfo(metrics: DisplayMetrics): String =
            "${metrics.widthPixels}x${metrics.heightPixels} @${metrics.densityDpi}dpi"
    }
}
