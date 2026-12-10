package com.kerenpandi71.jackprodesktop.core

import android.os.IBinder
import android.util.Log
import android.view.InputEvent
import android.view.KeyEvent
import android.view.MotionEvent
import rikka.shizuku.SystemServiceHelper
import rikka.shizuku.ShizukuBinderWrapper
import java.lang.reflect.Method

class InputInjector(private val displayId: Int) {

    private var inputManager: Any? = null
    private var injectMethod: Method? = null
    private var displayIdSetter: Method? = null
    private var directReady = false

    fun setup(): Boolean {
        HiddenApi.ensure()
        try {
            val binder = ShizukuBinderWrapper(SystemServiceHelper.getSystemService("input"))
            val stubClass = Class.forName("android.hardware.input.IInputManager\$Stub")
            val asInterface = stubClass.getDeclaredMethod("asInterface", IBinder::class.java)
            val manager = asInterface.invoke(null, binder)
            injectMethod = manager.javaClass.methods.firstOrNull {
                it.name == "injectInputEvent"
            }
            inputManager = manager
            try {
                displayIdSetter = MotionEvent::class.java.getMethod(
                    "setDisplayId", Int::class.javaPrimitiveType
                )
            } catch (t: Throwable) {
                displayIdSetter = null
            }
            directReady = inputManager != null && injectMethod != null
        } catch (t: Throwable) {
            Log.w("InputInjector", "direct injection tidak tersedia: ${t.message}")
            directReady = false
        }
        return directReady
    }

    fun directAvailable(): Boolean = directReady

    private fun tagDisplay(e: MotionEvent): MotionEvent {
        try {
            displayIdSetter?.invoke(e, displayId)
        } catch (t: Throwable) {
            Log.w("InputInjector", "setDisplayId gagal: ${t.message}")
        }
        return e
    }

    fun injectMotion(e: MotionEvent): Boolean {
        if (!directReady) return false
        return try {
            injectMethod!!.invoke(inputManager, tagDisplay(e), 0) as Boolean
        } catch (t: Throwable) {
            Log.w("InputInjector", "injectMotion gagal: ${t.message}")
            false
        }
    }

    fun injectKey(e: KeyEvent): Boolean {
        if (!directReady) return false
        return try {
            runCatching {
                KeyEvent::class.java.getMethod("setDisplayId", Int::class.javaPrimitiveType)
                    .invoke(e, displayId)
            }
            injectMethod!!.invoke(inputManager, e, 0) as Boolean
        } catch (t: Throwable) {
            Log.w("InputInjector", "injectKey gagal: ${t.message}")
            false
        }
    }

    fun key(code: Int, down: Boolean): Boolean {
        val ev = KeyEvent(
            if (down) KeyEvent.ACTION_DOWN else KeyEvent.ACTION_UP, code
        )
        if (injectKey(ev)) return true
        return ShizukuShell.exec("input keyevent $code") != null
    }

    private fun sendKeyOnce(code: Int): Boolean {
        if (directReady) {
            val down = KeyEvent(KeyEvent.ACTION_DOWN, code)
            val up = KeyEvent(KeyEvent.ACTION_UP, code)
            if (injectKey(down) && injectKey(up)) return true
        }
        return ShizukuShell.exec("input -d $displayId keyevent $code") != null
    }

    fun tap(x: Float, y: Float): Boolean {
        if (directReady) {
            val now = System.currentTimeMillis()
            val down = MotionEvent.obtain(now, now, MotionEvent.ACTION_DOWN, x, y, 0)
            val up = MotionEvent.obtain(now, now + 60, MotionEvent.ACTION_UP, x, y, 0)
            val ok = injectMotion(down) && injectMotion(up)
            down.recycle(); up.recycle()
            if (ok) return true
        }
        val rc = ShizukuShell.exec("input -d $displayId tap ${x.toInt()} ${y.toInt()}")
        if (rc != null) return true
        return ShizukuShell.exec("input tap ${x.toInt()} ${y.toInt()}") != null
    }

    fun swipe(x1: Float, y1: Float, x2: Float, y2: Float, durationMs: Int): Boolean {
        val okDirect = if (directReady) {
            val now = System.currentTimeMillis()
            val down = MotionEvent.obtain(now, now, MotionEvent.ACTION_DOWN, x1, y1, 0)
            val up = MotionEvent.obtain(now, now + durationMs.toLong(), MotionEvent.ACTION_UP, x2, y2, 0)
            val ok = injectMotion(down) && injectMotion(up)
            down.recycle(); up.recycle()
            ok
        } else false
        if (okDirect) return true
        val rc = ShizukuShell.exec(
            "input -d $displayId swipe ${x1.toInt()} ${y1.toInt()} ${x2.toInt()} ${y2.toInt()} $durationMs"
        )
        if (rc != null) return true
        return ShizukuShell.exec(
            "input swipe ${x1.toInt()} ${y1.toInt()} ${x2.toInt()} ${y2.toInt()} $durationMs"
        ) != null
    }

    fun home(): Boolean = sendKeyOnce(KeyEvent.KEYCODE_HOME)
    fun back(): Boolean = sendKeyOnce(KeyEvent.KEYCODE_BACK)
    fun recents(): Boolean = sendKeyOnce(KeyEvent.KEYCODE_APP_SWITCH)
}
