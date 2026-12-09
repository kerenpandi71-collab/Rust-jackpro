package com.kerenpandi71.jackprodesktop.core

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

data class Workspace(
    val name: String,
    val apps: List<String>
)

class WorkspaceStore(context: Context) {

    private val dir = File(context.filesDir, "workspaces").apply { mkdirs() }

    fun list(): List<Workspace> {
        return dir.listFiles { f -> f.extension == "json" }
            ?.mapNotNull { f ->
                try {
                    val obj = JSONObject(f.readText())
                    val apps = mutableListOf<String>()
                    val arr = obj.optJSONArray("apps") ?: JSONArray()
                    for (i in 0 until arr.length()) apps.add(arr.getString(i))
                    Workspace(f.nameWithoutExtension, apps)
                } catch (t: Throwable) {
                    null
                }
            }
            ?.sortedBy { it.name }
            ?: emptyList()
    }

    fun save(name: String, appKeys: List<String>): Boolean {
        if (name.isBlank()) return false
        val safe = name.replace(Regex("[^A-Za-z0-9_-]"), "_").take(40)
        if (safe.isBlank()) return false
        val obj = JSONObject()
        obj.put("name", safe)
        obj.put("apps", JSONArray(appKeys))
        return try {
            File(dir, "$safe.json").writeText(obj.toString(2))
            true
        } catch (t: Throwable) {
            false
        }
    }

    fun delete(name: String) {
        val safe = name.replace(Regex("[^A-Za-z0-9_-]"), "_").take(40)
        File(dir, "$safe.json").delete()
    }
}
