package com.mirrorx.app.transport

import com.mirrorx.app.encoder.EncodedFrame
import java.io.OutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * MRX1 wire format:
 *   MAGIC       4  bytes  "MRX1"
 *   TYPE        1  byte
 *   FLAGS       1  byte
 *   HEADER_LEN  2  bytes  big-endian
 *   PTS_US      8  bytes  big-endian
 *   PAYLOAD_LEN 4  bytes  big-endian
 *   PAYLOAD     n  bytes
 */
class FramePacketWriter(private val out: OutputStream) {

    private val header = ByteBuffer.allocate(HEADER_LEN).order(ByteOrder.BIG_ENDIAN)

    fun writeHello(json: String) {
        val bytes = json.toByteArray(Charsets.UTF_8)
        writePacket(TYPE_HELLO, 0, 0, bytes, 0, bytes.size)
    }

    fun writeVideoConfig(json: String) {
        val bytes = json.toByteArray(Charsets.UTF_8)
        writePacket(TYPE_VIDEO_CONFIG, 0, 0, bytes, 0, bytes.size)
    }

    fun writeVideoFrame(frame: EncodedFrame, payload: ByteArray, length: Int) {
        var flags = 0
        if (frame.isKeyFrame) flags = flags or FLAG_KEYFRAME
        if (frame.isCodecConfig) flags = flags or FLAG_CODEC_CONFIG
        flags = flags or FLAG_END_OF_FRAME
        writePacket(TYPE_VIDEO_FRAME, flags, frame.ptsUs, payload, 0, length)
    }

    @Synchronized
    private fun writePacket(
        type: Int,
        flags: Int,
        ptsUs: Long,
        payload: ByteArray,
        offset: Int,
        length: Int
    ) {
        header.clear()
        header.put(MAGIC)
        header.put(type.toByte())
        header.put(flags.toByte())
        header.putShort(HEADER_LEN.toShort())
        header.putLong(ptsUs)
        header.putInt(length)
        out.write(header.array(), 0, HEADER_LEN)
        if (length > 0) out.write(payload, offset, length)
        out.flush()
    }

    companion object {
        const val HEADER_LEN = 20
        const val TYPE_HELLO: Int = 0x01
        const val TYPE_VIDEO_CONFIG: Int = 0x02
        const val TYPE_VIDEO_FRAME: Int = 0x03
        const val TYPE_HEARTBEAT: Int = 0x04
        const val TYPE_ERROR: Int = 0x05

        const val FLAG_KEYFRAME = 0x01
        const val FLAG_CODEC_CONFIG = 0x02
        const val FLAG_END_OF_FRAME = 0x04

        val MAGIC = byteArrayOf('M'.code.toByte(), 'R'.code.toByte(), 'X'.code.toByte(), '1'.code.toByte())
    }
}
