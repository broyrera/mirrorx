package com.mirrorx.app.capture

import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.projection.MediaProjection
import android.os.Handler
import android.view.Surface
import com.mirrorx.app.core.Logger

class ScreenCaptureSession(
    private val projection: MediaProjection,
    private val display: DisplayInfo
) {
    private var virtualDisplay: VirtualDisplay? = null
    private var stopCallback: MediaProjection.Callback? = null

    fun start(surface: Surface, handler: Handler, onStop: () -> Unit) {
        stopCallback = object : MediaProjection.Callback() {
            override fun onStop() {
                Logger.i("MediaProjection stopped")
                onStop()
            }
        }
        projection.registerCallback(stopCallback!!, handler)

        virtualDisplay = projection.createVirtualDisplay(
            "MirrorX-VD",
            display.width,
            display.height,
            display.densityDpi,
            DisplayManager.VIRTUAL_DISPLAY_FLAG_PUBLIC,
            surface,
            null,
            handler
        )
        Logger.i("VirtualDisplay created ${display.width}x${display.height} @${display.densityDpi}dpi")
    }

    fun resizeSurface(surface: Surface, info: DisplayInfo) {
        virtualDisplay?.surface = surface
        virtualDisplay?.resize(info.width, info.height, info.densityDpi)
    }

    fun release() {
        virtualDisplay?.release()
        virtualDisplay = null
        stopCallback?.let { projection.unregisterCallback(it) }
        stopCallback = null
        projection.stop()
    }
}
