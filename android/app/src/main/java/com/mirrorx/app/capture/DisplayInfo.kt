package com.mirrorx.app.capture

import android.content.Context
import android.hardware.display.DisplayManager
import android.util.DisplayMetrics
import android.view.Display

data class DisplayInfo(
    val width: Int,
    val height: Int,
    val densityDpi: Int,
    val rotation: Int
) {
    fun fitWithin(maxSize: Int): DisplayInfo {
        val long = maxOf(width, height)
        if (long <= maxSize) return this
        val scale = maxSize.toDouble() / long
        val w = (width * scale).toInt().alignDown(2)
        val h = (height * scale).toInt().alignDown(2)
        return copy(width = w, height = h)
    }

    private fun Int.alignDown(n: Int): Int = this - (this % n)

    companion object {
        fun fromContext(ctx: Context): DisplayInfo {
            val dm = ctx.getSystemService(Context.DISPLAY_SERVICE) as DisplayManager
            val display: Display = dm.getDisplay(Display.DEFAULT_DISPLAY)
            val metrics = DisplayMetrics().also { display.getRealMetrics(it) }
            return DisplayInfo(
                width = metrics.widthPixels,
                height = metrics.heightPixels,
                densityDpi = metrics.densityDpi,
                rotation = display.rotation
            )
        }
    }
}
