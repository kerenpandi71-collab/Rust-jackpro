package com.kerenpandi71.jackprodesktop.shell

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.view.View
import kotlin.random.Random

class WallpaperView(context: Context) : View(context) {

    private val blobs = List(7) {
        Blob(
            cx = Random.nextFloat(),
            cy = Random.nextFloat(),
            r = 0.18f + Random.nextFloat() * 0.25f,
            color = listOf(
                Color.argb(90, 70, 110, 255),
                Color.argb(80, 180, 70, 220),
                Color.argb(80, 30, 190, 190),
                Color.argb(70, 255, 120, 80)
            )[it % 4]
        )
    }

    private data class Blob(val cx: Float, val cy: Float, val r: Float, val color: Int)

    private val bgPaint = Paint()
    private val blobPaint = Paint(Paint.ANTI_ALIAS_FLAG)

    override fun onDraw(canvas: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        if (w <= 0 || h <= 0) return
        bgPaint.shader = LinearGradient(
            0f, 0f, w, h,
            Color.rgb(14, 16, 34),
            Color.rgb(38, 22, 66),
            Shader.TileMode.CLAMP
        )
        canvas.drawRect(0f, 0f, w, h, bgPaint)
        for (b in blobs) {
            blobPaint.shader = RadialGradient(
                b.cx * w, b.cy * h, b.r * maxOf(w, h),
                b.color, Color.TRANSPARENT,
                Shader.TileMode.CLAMP
            )
            canvas.drawCircle(b.cx * w, b.cy * h, b.r * maxOf(w, h), blobPaint)
        }
    }
}
