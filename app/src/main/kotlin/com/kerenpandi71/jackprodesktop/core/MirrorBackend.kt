package com.kerenpandi71.jackprodesktop.core

import android.os.Binder
import android.os.IBinder
import android.util.Log
import android.view.Surface
import java.lang.reflect.InvocationHandler
import java.lang.reflect.Method
import java.lang.reflect.Proxy
import rikka.shizuku.ShizukuBinderWrapper
import rikka.shizuku.SystemServiceHelper

object MirrorBackend {
    private const val TAG = "MirrorBackend"

    private const val FLAG_PUBLIC = 1
    private const val FLAG_AUTO_MIRROR = 1 shl 4
    private const val FLAG_TRUSTED = 1 shl 10

    private val FLAG_LADDER = intArrayOf(
        FLAG_PUBLIC or FLAG_AUTO_MIRROR or FLAG_TRUSTED,
        FLAG_PUBLIC or FLAG_AUTO_MIRROR
    )

    class Handle(
        private val service: Any,
        private val releaseMethod: Method?,
        private val setSurfaceMethod: Method?,
        private val callback: Any
    ) {
        fun setSurface(surface: Surface): Boolean = runCatching {
            val method = setSurfaceMethod ?: return false
            val args = method.parameterTypes.mapIndexed { index, type ->
                when {
                    index == 0 -> callback
                    type == Surface::class.java -> surface
                    else -> defaultArgument(type, "")
                }
            }.toTypedArray()
            method.invoke(service, *args)
            true
        }.getOrDefault(false)

        fun release() {
            runCatching {
                releaseMethod?.invoke(service, *releaseMethod.parameterTypes.mapIndexed { index, type ->
                    when {
                        index == 0 -> callback
                        else -> defaultArgument(type, "")
                    }
                }.toTypedArray())
            }.onFailure { Log.w(TAG, "release mirror gagal: ${it.message}") }
        }
    }

    fun attach(
        displayIdToMirror: Int,
        surface: Surface,
        width: Int,
        height: Int,
        dpi: Int,
        packageName: String
    ): Handle? {
        return try {
        val binder = ShizukuBinderWrapper(SystemServiceHelper.getSystemService("display"))
        val stub = Class.forName("android.hardware.display.IDisplayManager\$Stub")
        val service = stub.getMethod("asInterface", IBinder::class.java).invoke(null, binder)
        val configClass = Class.forName("android.hardware.display.VirtualDisplayConfig")
        val builderClass = Class.forName("android.hardware.display.VirtualDisplayConfig\$Builder")
        val callbackClass = Class.forName("android.hardware.display.IVirtualDisplayCallback")
        val callback = Proxy.newProxyInstance(
            callbackClass.classLoader,
            arrayOf(callbackClass),
            LifecycleHandler()
        )

        val creation = stub.interfaces.firstOrNull { it.name == IDISPLAY_MANAGER }
            ?.methods
            ?.firstOrNull { method ->
                method.name == "createVirtualDisplay" &&
                    method.parameterTypes.any { configClass.isAssignableFrom(it) } &&
                    method.parameterTypes.any { callbackClass.isAssignableFrom(it) }
            }
            ?: Class.forName(IDISPLAY_MANAGER).methods.firstOrNull { method ->
                method.name == "createVirtualDisplay" &&
                    method.parameterTypes.any { configClass.isAssignableFrom(it) } &&
                    method.parameterTypes.any { callbackClass.isAssignableFrom(it) }
            }
            ?: return null

        val setSurfaceMethod = Class.forName(IDISPLAY_MANAGER).methods.firstOrNull { method ->
            method.name == "setVirtualDisplaySurface" &&
                method.parameterTypes.firstOrNull()?.isAssignableFrom(callbackClass) == true
        }
        val releaseMethod = Class.forName(IDISPLAY_MANAGER).methods.firstOrNull { method ->
            method.name == "releaseVirtualDisplay" &&
                method.parameterTypes.firstOrNull()?.isAssignableFrom(callbackClass) == true
        }

        var lastError: Throwable? = null
        for (flags in FLAG_LADDER) {
            try {
                val config = buildConfig(
                    builderClass, configClass,
                    "jackpro-mirror", width, height, dpi, surface, displayIdToMirror, flags
                )
                val args = creation.parameterTypes.map { type ->
                    when {
                        configClass.isAssignableFrom(type) -> config
                        callbackClass.isAssignableFrom(type) -> callback
                        type == String::class.java -> packageName
                        else -> defaultArgument(type, packageName)
                    }
                }.toTypedArray()
                val displayId = creation.invoke(service, *args) as? Number ?: continue
                Log.i(TAG, "mirror aktif: display=$displayId flags=$flags")
                return Handle(service, releaseMethod, setSurfaceMethod, callback)
            } catch (t: Throwable) {
                lastError = t
            }
        }
        Log.w(TAG, "mirror gagal: ${lastError?.message}")
        null
        } catch (t: Throwable) {
            Log.w(TAG, "mirror backend tidak tersedia: ${t.message}")
            null
        }
    }

    private fun buildConfig(
        builderClass: Class<*>,
        configClass: Class<*>,
        name: String,
        width: Int,
        height: Int,
        dpi: Int,
        surface: Surface,
        displayIdToMirror: Int,
        flags: Int
    ): Any {
        val builder = builderClass.getConstructor(
            String::class.java,
            Int::class.javaPrimitiveType,
            Int::class.javaPrimitiveType,
            Int::class.javaPrimitiveType
        ).newInstance(name, width, height, dpi)
        builderClass.methods.first { it.name == "setSurface" }.invoke(builder, surface)
        builderClass.methods.first { it.name == "setDisplayIdToMirror" }
            .invoke(builder, displayIdToMirror)
        builderClass.methods.first { it.name == "setFlags" }.invoke(builder, flags)
        return builderClass.methods.first { it.name == "build" && it.parameterTypes.isEmpty() }
            .invoke(builder)
            ?.also { check(configClass.isAssignableFrom(it.javaClass)) }
            ?: error("VirtualDisplayConfig null")
    }

    private fun defaultArgument(type: Class<*>, packageName: String): Any? = when {
        type == String::class.java -> packageName
        IBinder::class.java.isAssignableFrom(type) -> null
        !type.isPrimitive -> null
        type == Boolean::class.javaPrimitiveType -> false
        type == Byte::class.javaPrimitiveType -> 0.toByte()
        type == Char::class.javaPrimitiveType -> '\u0000'
        type == Short::class.javaPrimitiveType -> 0.toShort()
        type == Int::class.javaPrimitiveType -> 0
        type == Long::class.javaPrimitiveType -> 0L
        type == Float::class.javaPrimitiveType -> 0f
        type == Double::class.javaPrimitiveType -> 0.0
        else -> null
    }

    private class LifecycleHandler : InvocationHandler {
        private val binder = Binder()
        override fun invoke(proxy: Any, method: Method, args: Array<out Any?>?): Any? = when {
            method.name == "asBinder" -> binder
            method.name == "toString" -> "JackProMirrorLifecycle"
            method.name == "hashCode" -> System.identityHashCode(proxy)
            method.name == "equals" -> proxy === args?.firstOrNull()
            method.returnType == Boolean::class.javaPrimitiveType -> false
            method.returnType == Int::class.javaPrimitiveType -> 0
            method.returnType == Long::class.javaPrimitiveType -> 0L
            else -> null
        }
    }

    private const val IDISPLAY_MANAGER = "android.hardware.display.IDisplayManager"
}
