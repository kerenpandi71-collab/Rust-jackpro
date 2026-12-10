package com.kerenpandi71.jackprodesktop.core

import android.content.pm.PackageManager
import android.util.Log
import rikka.shizuku.Shizuku

object ShizukuShell {

    fun binderAlive(): Boolean = try {
        Shizuku.pingBinder()
    } catch (t: Throwable) {
        false
    }

    fun granted(): Boolean = try {
        binderAlive() && Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED
    } catch (t: Throwable) {
        false
    }

    fun available(): Boolean = granted()

    private fun newProcess(command: String): Process? = try {
        val m = Shizuku::class.java.getDeclaredMethod(
            "newProcess",
            Array<String>::class.java,
            Array<String>::class.java,
            String::class.java
        )
        m.isAccessible = true
        m.invoke(null, arrayOf("sh", "-c", command), null, null) as Process
    } catch (t: Throwable) {
        Log.w("ShizukuShell", "newProcess gagal: ${t.message}")
        null
    }

    fun exec(command: String): Int? = try {
        newProcess(command)?.waitFor()
    } catch (t: Throwable) {
        Log.w("ShizukuShell", "exec gagal: ${t.message}")
        null
    }

    fun execOutput(command: String): String? {
        return try {
            val process = newProcess(command) ?: return null
            val out = process.inputStream.bufferedReader().use { it.readText() }
            process.waitFor()
            out
        } catch (t: Throwable) {
            Log.w("ShizukuShell", "execOutput gagal: ${t.message}")
            null
        }
    }
}
