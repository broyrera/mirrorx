package com.mirrorx.app.encoder

import android.media.MediaCodec
import android.media.MediaFormat
import android.os.Handler
import android.os.HandlerThread
import android.view.Surface
import com.mirrorx.app.core.Logger
import com.mirrorx.app.core.MirrorConfig
import java.util.concurrent.atomic.AtomicBoolean

class VideoEncoder(
    private val config: MirrorConfig,
    private val width: Int,
    private val height: Int,
    private val onFrame: (EncodedFrame) -> Unit,
    private val onFormatChanged: (MediaFormat) -> Unit
) {
    private var codec: MediaCodec? = null
    private var inputSurface: Surface? = null
    private var thread: HandlerThread? = null
    private var handler: Handler? = null
    private val running = AtomicBoolean(false)

    fun start(): Surface {
        val mime = config.codec
        val codec = MediaCodec.createEncoderByType(mime)
        val format = CodecConfig.buildFormat(config, width, height)

        thread = HandlerThread("mirrorx-encoder").also { it.start() }
        handler = Handler(thread!!.looper)

        codec.setCallback(callback, handler)
        codec.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        val surface = codec.createInputSurface()
        codec.start()
        running.set(true)

        this.codec = codec
        this.inputSurface = surface
        Logger.i("Encoder started: $mime ${width}x${height} ${config.bitrate}bps ${config.fps}fps")
        return surface
    }

    fun requestKeyFrame() {
        val params = android.os.Bundle().apply {
            putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0)
        }
        runCatching { codec?.setParameters(params) }
    }

    fun stop() {
        if (!running.compareAndSet(true, false)) return
        runCatching { codec?.signalEndOfInputStream() }
        runCatching { codec?.stop() }
        runCatching { codec?.release() }
        codec = null
        inputSurface?.release()
        inputSurface = null
        thread?.quitSafely()
        thread = null
        handler = null
        Logger.i("Encoder stopped")
    }

    private val callback = object : MediaCodec.Callback() {
        override fun onInputBufferAvailable(codec: MediaCodec, index: Int) = Unit

        override fun onOutputBufferAvailable(
            codec: MediaCodec,
            index: Int,
            info: MediaCodec.BufferInfo
        ) {
            if (!running.get()) return
            try {
                val buffer = codec.getOutputBuffer(index) ?: run {
                    codec.releaseOutputBuffer(index, false)
                    return
                }
                buffer.position(info.offset)
                buffer.limit(info.offset + info.size)

                val isCodecConfig = info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG != 0
                val isKey = info.flags and MediaCodec.BUFFER_FLAG_KEY_FRAME != 0

                if (info.size > 0) {
                    onFrame(
                        EncodedFrame(
                            buffer = buffer,
                            size = info.size,
                            ptsUs = info.presentationTimeUs,
                            isKeyFrame = isKey,
                            isCodecConfig = isCodecConfig
                        )
                    )
                }
                codec.releaseOutputBuffer(index, false)
            } catch (t: Throwable) {
                Logger.e("encoder output error", t)
            }
        }

        override fun onError(codec: MediaCodec, e: MediaCodec.CodecException) {
            Logger.e("encoder error: ${e.message}", e)
        }

        override fun onOutputFormatChanged(codec: MediaCodec, format: MediaFormat) {
            Logger.i("Encoder output format: $format")
            onFormatChanged(format)
        }
    }
}
