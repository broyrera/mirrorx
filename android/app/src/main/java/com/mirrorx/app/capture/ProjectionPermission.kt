package com.mirrorx.app.capture

import android.content.Context
import android.content.Intent
import android.media.projection.MediaProjectionManager

object ProjectionPermission {
    fun createRequestIntent(context: Context): Intent {
        val manager = context.getSystemService(Context.MEDIA_PROJECTION_SERVICE)
            as MediaProjectionManager
        return manager.createScreenCaptureIntent()
    }

    fun manager(context: Context): MediaProjectionManager =
        context.getSystemService(Context.MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
}
