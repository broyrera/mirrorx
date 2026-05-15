package com.mirrorx.app.encoder

import android.media.MediaCodecInfo
import android.media.MediaFormat
import com.mirrorx.app.core.MirrorConfig

object CodecConfig {
    fun buildFormat(config: MirrorConfig, width: Int, height: Int): MediaFormat {
        return MediaFormat.createVideoFormat(config.codec, width, height).apply {
            setInteger(
                MediaFormat.KEY_COLOR_FORMAT,
                MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface
            )
            setInteger(MediaFormat.KEY_BIT_RATE, config.bitrate)
            setInteger(MediaFormat.KEY_FRAME_RATE, config.fps)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, config.iFrameIntervalSeconds)
            setInteger(MediaFormat.KEY_BITRATE_MODE, MediaCodecInfo.EncoderCapabilities.BITRATE_MODE_VBR)
            setInteger(MediaFormat.KEY_LATENCY, 1)
            setInteger(MediaFormat.KEY_PRIORITY, 0)
            setFloat(MediaFormat.KEY_MAX_FPS_TO_ENCODER, config.fps.toFloat())
        }
    }
}
