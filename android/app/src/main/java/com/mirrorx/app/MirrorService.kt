package com.mirrorx.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.media.projection.MediaProjection
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import com.mirrorx.app.capture.DisplayInfo
import com.mirrorx.app.capture.ProjectionPermission
import com.mirrorx.app.capture.ScreenCaptureSession
import com.mirrorx.app.core.Logger
import com.mirrorx.app.core.MirrorConfig
import com.mirrorx.app.encoder.EncodedFrame
import com.mirrorx.app.encoder.VideoEncoder
import com.mirrorx.app.transport.FramePacketWriter
import com.mirrorx.app.transport.StreamServer
import kotlin.concurrent.thread

class MirrorService : Service() {

    private val config = MirrorConfig()
    private var projection: MediaProjection? = null
    private var capture: ScreenCaptureSession? = null
    private var encoder: VideoEncoder? = null
    private val stream = StreamServer(config)

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent == null) {
            stopSelf()
            return START_NOT_STICKY
        }
        startForegroundCompat()

        val code = intent.getIntExtra(EXTRA_RESULT_CODE, 0)
        val data: Intent? = intent.getParcelableExtra(EXTRA_RESULT_DATA)
        if (code == 0 || data == null) {
            Logger.e("Missing projection result")
            stopSelf()
            return START_NOT_STICKY
        }

        projection = ProjectionPermission.manager(this).getMediaProjection(code, data)
            ?: run {
                Logger.e("getMediaProjection returned null")
                stopSelf()
                return START_NOT_STICKY
            }

        thread(name = "mirrorx-bootstrap") {
            try {
                startPipeline()
            } catch (t: Throwable) {
                Logger.e("pipeline failed", t)
                shutdown()
            }
        }
        return START_NOT_STICKY
    }

    private fun startPipeline() {
        val info = DisplayInfo.fromContext(this).fitWithin(config.maxSize)
        Logger.i("Display fit -> ${info.width}x${info.height}")

        val writer = stream.connect()
        writer.writeHello(
            """{"app":"mirrorx","version":1,"codec":"${codecShort()}","width":${info.width},"height":${info.height},"fps":${config.fps},"bitrate":${config.bitrate},"orientation":${info.rotation}}"""
        )

        val enc = VideoEncoder(
            config = config,
            width = info.width,
            height = info.height,
            onFrame = { frame -> dispatchFrame(writer, frame) },
            onFormatChanged = { fmt -> Logger.d("format: $fmt") }
        )
        val surface = enc.start()
        encoder = enc

        val session = ScreenCaptureSession(projection!!, info)
        session.start(surface, android.os.Handler(mainLooper)) { shutdown() }
        capture = session
    }

    private val scratch = ByteArray(1 shl 20)

    private fun dispatchFrame(writer: FramePacketWriter, frame: EncodedFrame) {
        val buf = if (frame.size > scratch.size) ByteArray(frame.size) else scratch
        frame.buffer.get(buf, 0, frame.size)
        writer.writeVideoFrame(frame, buf, frame.size)
    }

    private fun codecShort(): String = when (config.codec) {
        MirrorConfig.MIME_H265 -> "h265"
        else -> "h264"
    }

    private fun shutdown() {
        runCatching { encoder?.stop() }
        runCatching { capture?.release() }
        runCatching { stream.close() }
        runCatching { projection?.stop() }
        encoder = null
        capture = null
        projection = null
        stopSelf()
    }

    override fun onDestroy() {
        shutdown()
        super.onDestroy()
    }

    private fun startForegroundCompat() {
        val mgr = getSystemService(NotificationManager::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && mgr.getNotificationChannel(CHANNEL) == null) {
            mgr.createNotificationChannel(
                NotificationChannel(CHANNEL, "MirrorX", NotificationManager.IMPORTANCE_LOW)
            )
        }
        val notif: Notification = NotificationCompat.Builder(this, CHANNEL)
            .setContentTitle("MirrorX")
            .setContentText("Mirroring active")
            .setSmallIcon(android.R.drawable.presence_video_online)
            .setOngoing(true)
            .build()

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(NOTIF_ID, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION)
        } else {
            startForeground(NOTIF_ID, notif)
        }
    }

    companion object {
        const val EXTRA_RESULT_CODE = "result_code"
        const val EXTRA_RESULT_DATA = "result_data"
        private const val CHANNEL = "mirrorx.capture"
        private const val NOTIF_ID = 1001
    }
}
