package com.mirrorx.app.core

import android.media.MediaFormat

data class MirrorConfig(
    val codec: String = MediaFormat.MIMETYPE_VIDEO_AVC,
    val maxSize: Int = 1920,
    val fps: Int = 60,
    val bitrate: Int = 16_000_000,
    val iFrameIntervalSeconds: Int = 1,
    val host: String = "127.0.0.1",
    val port: Int = 27183
) {
    companion object {
        const val MIME_H264 = MediaFormat.MIMETYPE_VIDEO_AVC
        const val MIME_H265 = MediaFormat.MIMETYPE_VIDEO_HEVC
    }
}
