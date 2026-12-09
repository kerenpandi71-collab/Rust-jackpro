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

    fun exec(command: String): Int? = try {
        val process = Shizuku.newProcess(arrayOf("sh", "-c", command), null, null)
        process.waitFor()
    } catch (t: Throwable) {
        Log.w("ShizukuShell", "exec gagal: ${t.message}")
        null
    }

    fun execOutput(command: String): String? = try {
        val process = Shizuku.newProcess(arrayOf("sh", "-c", command), null, null)
        val out = process.inputStream.bufferedReader().use { it.readText() }
        process.waitFor()
        out
    } catch (t: Throwable) {
        Log.w("ShizukuShell", "execOutput gagal: ${t.message}")
        null
    }
}
