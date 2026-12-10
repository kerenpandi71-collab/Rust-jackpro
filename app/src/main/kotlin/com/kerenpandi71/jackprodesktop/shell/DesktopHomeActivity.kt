package com.kerenpandi71.jackprodesktop.shell

import android.app.Activity
import android.os.Bundle
import android.view.Display
import com.kerenpandi71.jackprodesktop.core.AppLauncher
import com.kerenpandi71.jackprodesktop.core.SessionState

class DesktopHomeActivity : Activity() {

    private var ui: DesktopUi? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val displayId = display?.displayId ?: Display.DEFAULT_DISPLAY
        val activity = this
        val newUi = DesktopUi(this, displayId, object : DesktopUi.Callbacks {
            override fun onAppLaunched(app: AppLauncher.Launchable) {
                SessionState.onAppLaunched(activity, app)
            }

            override fun onInjectorRequest() = SessionState.injector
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
}
