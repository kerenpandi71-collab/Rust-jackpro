package com.kerenpandi71.jackprodesktop.core

import android.os.Binder
import android.os.Build
import android.os.IBinder
import android.util.Log
import android.view.Surface
import android.view.SurfaceControl
import android.view.SurfaceView
import java.lang.reflect.InvocationHandler
import java.lang.reflect.Method
import java.lang.reflect.Proxy
import rikka.shizuku.ShizukuBinderWrapper
import rikka.shizuku.SystemServiceHelper

object MirrorBackend {
    private const val TAG = "MirrorBackend"
    private const val IDISPLAY_MANAGER = "android.hardware.display.IDisplayManager"

    private const val FLAG_PUBLIC = 1
    private const val FLAG_AUTO_MIRROR = 1 shl 4
    private const val FLAG_TRUSTED = 1 shl 10

    class Handle(
        private val releaseVirtualDisplay: (() -> Unit)?,
        private val releaseLayer: (() -> Unit)?,
        private val service: Any?,
        private val setSurfaceMethod: Method?,
        private val callback: Any?
    ) {
        fun setSurface(surface: Surface): Boolean {
            val method = setSurfaceMethod ?: return false
            val svc = service ?: return false
            val cb = callback ?: return false
            return runCatching {
                val args = method.parameterTypes.mapIndexed { index, type ->
                    when {
                        index == 0 -> cb
                        type == Surface::class.java -> surface
                        else -> defaultArgument(type, "")
                    }
                }.toTypedArray()
                method.invoke(svc, *args)
                true
            }.getOrDefault(false)
        }

        fun release() {
            releaseVirtualDisplay?.let { runCatching(it) }
            releaseLayer?.let { runCatching(it) }
        }
    }

    fun attach(
        displayIdToMirror: Int,
        host: SurfaceView,
        contentWidth: Int,
        contentHeight: Int,
        dpi: Int,
        packageName: String
    ): Handle? {
        val hostWidth = host.width.takeIf { it > 0 } ?: contentWidth
        val hostHeight = host.height.takeIf { it > 0 } ?: contentHeight
        val surface = host.holder?.surface
        if (surface != null && surface.isValid) {
            attachViaVirtualDisplay(
                displayIdToMirror, surface, hostWidth, hostHeight,
                contentWidth, contentHeight, dpi, packageName
            )?.let { return it }
        }
        if (Build.VERSION.SDK_INT >= 29) {
            attachViaWindowManager(
                displayIdToMirror, host, hostWidth, hostHeight,
                contentWidth, contentHeight
            )?.let { return it }
            attachViaSurfaceControl(
                displayIdToMirror, host, hostWidth, hostHeight,
                contentWidth, contentHeight
            )?.let { return it }
        }
        OperationLog.e(TAG, "Semua backend mirror gagal")
        return null
    }

    private fun attachViaVirtualDisplay(
        displayIdToMirror: Int,
        surface: Surface,
        hostWidth: Int,
        hostHeight: Int,
        contentWidth: Int,
        contentHeight: Int,
        dpi: Int,
        packageName: String
    ): Handle? {
        return try {
        val binder = ShizukuBinderWrapper(SystemServiceHelper.getSystemService("display"))
        val stub = Class.forName("$IDISPLAY_MANAGER\$Stub")
        val service = stub.getMethod("asInterface", IBinder::class.java).invoke(null, binder)
        val managerClass = Class.forName(IDISPLAY_MANAGER)
        val configClass = Class.forName("android.hardware.display.VirtualDisplayConfig")
        val builderClass = Class.forName("android.hardware.display.VirtualDisplayConfig\$Builder")
        val callbackClass = Class.forName("android.hardware.display.IVirtualDisplayCallback")
        val callback = Proxy.newProxyInstance(
            callbackClass.classLoader,
            arrayOf(callbackClass),
            LifecycleHandler()
        )
        val creation = managerClass.methods.firstOrNull { method ->
            method.name == "createVirtualDisplay" &&
                method.parameterTypes.any { configClass.isAssignableFrom(it) } &&
                method.parameterTypes.any { callbackClass.isAssignableFrom(it) }
        } ?: run {
            OperationLog.e(TAG, "createVirtualDisplay(VirtualDisplayConfig) tidak ditemukan")
            return null
        }
        val setSurfaceMethod = managerClass.methods.firstOrNull { method ->
            method.name == "setVirtualDisplaySurface" &&
                method.parameterTypes.firstOrNull()?.isAssignableFrom(callbackClass) == true
        }
        val releaseMethod = managerClass.methods.firstOrNull { method ->
            method.name == "releaseVirtualDisplay" &&
                method.parameterTypes.firstOrNull()?.isAssignableFrom(callbackClass) == true
        }
        // Display mirror TANPA FLAG_TRUSTED dulu: dengan force_desktop_mode, display
        // trusted dianggap decorated sehingga sistem mengira dia punya konten sendiri
        // dan ContentRecorder mem-pause mirror (layar gelap). Fallback ke trusted.
        val ladder = listOf(
            FLAG_PUBLIC or FLAG_AUTO_MIRROR,
            FLAG_PUBLIC or FLAG_AUTO_MIRROR or FLAG_TRUSTED
        )
        var lastError: Throwable? = null
        for (flags in ladder) {
            try {
                val config = buildConfig(
                    builderClass, configClass, "jackpro-mirror",
                    hostWidth, hostHeight, dpi, surface, displayIdToMirror, flags
                )
                val args = creation.parameterTypes.map { type ->
                    when {
                        configClass.isAssignableFrom(type) -> config
                        callbackClass.isAssignableFrom(type) -> callback
                        type == String::class.java -> packageName
                        else -> defaultArgument(type, packageName)
                    }
                }.toTypedArray()
                val result = creation.invoke(service, *args) as? Number
                if (result == null || result.toInt() < 0) {
                    throw IllegalStateException("display id ditolak: $result")
                }
                OperationLog.i(TAG, "virtual_display OK id=${result.toInt()} flags=$flags")
                return Handle(
                    releaseVirtualDisplay = releaseMethod?.let { method ->
                        {
                            val rargs = method.parameterTypes.mapIndexed { index, type ->
                                when {
                                    index == 0 -> callback
                                    else -> defaultArgument(type, "")
                                }
                            }.toTypedArray()
                            method.invoke(service, *rargs)
                        }
                    },
                    releaseLayer = null,
                    service = service,
                    setSurfaceMethod = setSurfaceMethod,
                    callback = callback
                )
            } catch (t: Throwable) {
                lastError = t
                OperationLog.w(TAG, "virtual_display flags=$flags gagal: ${t.message}")
            }
        }
        Log.w(TAG, "mirror gagal: semua flag ditolak")
                null
        } catch (t: Throwable) {
            OperationLog.w(TAG, "virtual_display backend tidak tersedia: ${t.message}")
            null
        }
    }

    private fun attachViaWindowManager(
        displayIdToMirror: Int,
        host: SurfaceView,
        hostWidth: Int,
        hostHeight: Int,
        contentWidth: Int,
        contentHeight: Int
    ): Handle? = try {
        val binder = ShizukuBinderWrapper(SystemServiceHelper.getSystemService("window"))
        val service = Class.forName("android.view.IWindowManager\$Stub")
            .getMethod("asInterface", IBinder::class.java).invoke(null, binder)
        val layer = SurfaceControl::class.java.getConstructor().newInstance() as SurfaceControl
        val mirrored = Class.forName("android.view.IWindowManager")
            .getMethod("mirrorDisplay", Int::class.javaPrimitiveType, SurfaceControl::class.java)
            .invoke(service, displayIdToMirror, layer) as Boolean
        if (!mirrored) {
            OperationLog.w(TAG, "IWindowManager.mirrorDisplay menolak")
            null
        } else {
            placeLayer(layer, host, hostWidth, hostHeight, contentWidth, contentHeight)
            OperationLog.i(TAG, "window_manager OK")
            Handle(releaseVirtualDisplay = null, releaseLayer = { releaseLayer(layer) },
                service = null, setSurfaceMethod = null, callback = null)
        }
    } catch (t: Throwable) {
        OperationLog.w(TAG, "window_manager gagal: ${t.message}")
        null
    }

    private fun attachViaSurfaceControl(
        displayIdToMirror: Int,
        host: SurfaceView,
        hostWidth: Int,
        hostHeight: Int,
        contentWidth: Int,
        contentHeight: Int
    ): Handle? = try {
        val method = SurfaceControl::class.java
            .getDeclaredMethod("mirrorDisplay", Int::class.javaPrimitiveType)
        method.isAccessible = true
        val layer = method.invoke(null, displayIdToMirror) as SurfaceControl
        placeLayer(layer, host, hostWidth, hostHeight, contentWidth, contentHeight)
        OperationLog.i(TAG, "surface_control OK")
        Handle(releaseVirtualDisplay = null, releaseLayer = { releaseLayer(layer) },
            service = null, setSurfaceMethod = null, callback = null)
    } catch (t: Throwable) {
        OperationLog.w(TAG, "surface_control gagal: ${t.message}")
        null
    }

    private fun placeLayer(
        layer: SurfaceControl,
        host: SurfaceView,
        hostWidth: Int,
        hostHeight: Int,
        contentWidth: Int,
        contentHeight: Int
    ) {
        val parent = SurfaceView::class.java
            .getMethod("getSurfaceControl").invoke(host) as SurfaceControl
        val scale = minOf(
            hostWidth.toFloat() / contentWidth,
            hostHeight.toFloat() / contentHeight
        )
        val offsetX = (hostWidth - contentWidth * scale) / 2f
        val offsetY = (hostHeight - contentHeight * scale) / 2f
        val transaction = SurfaceControl.Transaction()
            .reparent(layer, parent)
            .setLayer(layer, 1)
            .setPosition(layer, offsetX, offsetY)
        SurfaceControl.Transaction::class.java.getMethod(
            "setMatrix", SurfaceControl::class.java,
            Float::class.javaPrimitiveType, Float::class.javaPrimitiveType,
            Float::class.javaPrimitiveType, Float::class.javaPrimitiveType
        ).invoke(transaction, layer, scale, 0f, 0f, scale)
        SurfaceControl.Transaction::class.java.getMethod(
            "setWindowCrop", SurfaceControl::class.java,
            Int::class.javaPrimitiveType, Int::class.javaPrimitiveType
        ).invoke(transaction, layer, contentWidth, contentHeight)
        SurfaceControl.Transaction::class.java
            .getMethod("show", SurfaceControl::class.java)
            .invoke(transaction, layer)
        transaction.apply()
    }

    private fun releaseLayer(layer: SurfaceControl) {
        runCatching {
            val removal = SurfaceControl.Transaction()
            SurfaceControl.Transaction::class.java
                .getMethod("remove", SurfaceControl::class.java)
                .invoke(removal, layer)
            removal.apply()
        }
        runCatching { layer.release() }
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
        val config = builderClass.methods
            .first { it.name == "build" && it.parameterTypes.isEmpty() }
            .invoke(builder) ?: error("VirtualDisplayConfig null")
        check(configClass.isAssignableFrom(config.javaClass))
        return config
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
}
