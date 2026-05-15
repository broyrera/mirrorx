package com.mirrorx.app.encoder

import java.nio.ByteBuffer

data class EncodedFrame(
    val buffer: ByteBuffer,
    val size: Int,
    val ptsUs: Long,
    val isKeyFrame: Boolean,
    val isCodecConfig: Boolean
)
