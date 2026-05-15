package com.mirrorx.app.transport

import com.mirrorx.app.core.Logger
import com.mirrorx.app.core.MirrorConfig
import java.io.BufferedOutputStream
import java.net.InetAddress
import java.net.Socket

/**
 * Outbound TCP connection to the desktop. Direction is set up by:
 *     adb reverse tcp:27183 tcp:27183
 * Phone-side connects to localhost:27183 → forwarded into the desktop listener.
 */
class StreamServer(private val config: MirrorConfig) {

    private var socket: Socket? = null
    var writer: FramePacketWriter? = null
        private set

    fun connect(): FramePacketWriter {
        Logger.i("Connecting to ${config.host}:${config.port}")
        val sock = Socket()
        sock.tcpNoDelay = true
        sock.connect(java.net.InetSocketAddress(InetAddress.getByName(config.host), config.port), 5_000)
        val out = BufferedOutputStream(sock.getOutputStream(), 1 shl 16)
        val w = FramePacketWriter(out)
        socket = sock
        writer = w
        Logger.i("Connected.")
        return w
    }

    fun close() {
        runCatching { socket?.close() }
        socket = null
        writer = null
    }
}
