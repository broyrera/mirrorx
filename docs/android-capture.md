# Android capture pipeline

## Flow

```
MainActivity
   ↓ ActivityResultContracts.StartActivityForResult
MediaProjectionManager.createScreenCaptureIntent()
   ↓ system consent dialog
RESULT_OK + Intent
   ↓ startForegroundService(MirrorService, EXTRA_RESULT_CODE, EXTRA_RESULT_DATA)
MirrorService.onStartCommand
   ↓ startForeground(... FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION)
   ↓ mediaProjectionManager.getMediaProjection(code, data)
ScreenCaptureSession + VideoEncoder
   ↓ MediaCodec.createInputSurface()
   ↓ projection.createVirtualDisplay(... surface ...)
MediaCodec callback → EncodedFrame → FramePacketWriter → TCP
```

## Why foreground first

On Android 14+ a service consuming `MediaProjection` must be in the foreground
with `foregroundServiceType=mediaProjection` **before** the call to
`MediaProjectionManager.getMediaProjection(...)`, otherwise the projection
token is rejected. We start the foreground notification at the very top of
`onStartCommand` and only then materialize the projection.

## Why VirtualDisplay → encoder Surface

`VirtualDisplay` renders the screen into a `Surface`. The `Surface` returned by
`MediaCodec.createInputSurface()` is what the GPU encoder consumes directly —
no readback, no YUV conversion in app code. This is the same path scrcpy uses
and is what gives us 60 fps at 2K with low latency.

## Dimension fitting

`DisplayInfo.fitWithin(maxSize)` shrinks the longer edge to `maxSize` and
aligns dimensions down to multiples of 2 (required by most hardware encoders).
This happens once at start; rotation handling is deferred to v2.

## Codec selection

`MirrorConfig.codec` is the MIME type passed to `MediaCodec.createEncoderByType`.
If the device lacks an H.265 encoder, `createEncoderByType` throws
`IOException` — we should fall back to H.264 (TODO).

Key encoder format hints:

- `KEY_COLOR_FORMAT = COLOR_FormatSurface` — surface-input mode.
- `KEY_BITRATE_MODE = BITRATE_MODE_VBR` — variable bitrate.
- `KEY_LATENCY = 1` — request low-latency tuning where supported.
- `KEY_I_FRAME_INTERVAL = 1` — one keyframe per second (good for reconnects).

## Backpressure

There is none right now. If the desktop reader stalls, `OutputStream.write`
blocks on the encoder callback thread, which back-pressures MediaCodec, which
back-pressures VirtualDisplay (drops frames at the compositor). This is
acceptable for v1 — for v2 we should drop B/P-frames or request an explicit
keyframe after a long stall.
