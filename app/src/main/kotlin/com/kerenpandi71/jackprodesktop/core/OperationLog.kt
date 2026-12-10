package com.kerenpandi71.jackprodesktop.core

import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

object OperationLog {
    private const val MAX = 200
    private val entries = ArrayDeque<String>()

    private val format = SimpleDateFormat("HH:mm:ss", Locale.getDefault())

    @Synchronized
    fun add(level: String, tag: String, message: String) {
        entries.addLast("${format.format(Date())} $level/$tag: $message")
        while (entries.size > MAX) entries.removeFirst()
    }

    fun i(tag: String, message: String) = add("I", tag, message)
    fun w(tag: String, message: String) = add("W", tag, message)
    fun e(tag: String, message: String) = add("E", tag, message)

    @Synchronized
    fun dump(): String =
        if (entries.isEmpty()) "(kosong)" else entries.joinToString("\n")

    @Synchronized
    fun clear() {
        entries.clear()
    }
}
