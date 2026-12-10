package com.kerenpandi71.jackprodesktop.core

import android.os.Build
import org.lsposed.hiddenapibypass.HiddenApiBypass

/**
 * Android 9+ blocks reflection on hidden framework APIs for normal apps.
 * Everything the desktop needs (IWindowManager.mirrorDisplay, IInputManager,
 * MotionEvent.setDisplayId, SurfaceControl matrix/crop, Display.getType) is
 * hidden, so without this exemption the mirror stays black and touches land
 * on the phone's main screen instead of the desktop.
 */
object HiddenApi {
    @Volatile
    private var done = false

    fun ensure() {
        if (done) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                HiddenApiBypass.addHiddenApiExemptions("L")
            } catch (t: Throwable) {
                OperationLog.w("HiddenApi", "bypass gagal: ${t.message}")
            }
        }
        done = true
    }
}
