# MirrorX architecture

```
┌────────────────────────────────────────────┐
│ Android App (Kotlin)                       │
│                                            │
│ MainActivity                               │
│   └─ request MediaProjection permission    │
│                                            │
│ MirrorService (foreground, mediaProjection)│
│   ├─ DisplayInfo.fromContext + fitWithin   │
│   ├─ StreamServer.connect (TCP client)     │
│   ├─ VideoEncoder.start → input Surface    │
│   ├─ ScreenCaptureSession.start(surface)   │
│   └─ encoder cb → FramePacketWriter        │
└────────────────────────────────────────────┘
                     │  MRX1 over TCP
                     │  (adb reverse tunnel)
                     ↓
┌────────────────────────────────────────────┐
│ Rust Desktop                               │
│                                            │
│ adb.rs       → `adb reverse tcp:PORT ...`  │
│ transport.rs → TcpListener.accept(1)       │
│ protocol.rs  → MRX1 framing                │
│ decoder.rs   → FFmpeg H.264/H.265 decode   │
│ renderer/   → winit window + wgpu YUV→RGB │
└────────────────────────────────────────────┘
```

## Networking direction

Phone is the TCP **client**, desktop is the TCP **listener**. With
`adb reverse tcp:27183 tcp:27183`, the phone's `connect("127.0.0.1", 27183)`
is tunneled into the desktop's `bind("127.0.0.1:27183")`. This matches the
scrcpy model and lets the desktop be launched first without caring about
phone-side IP discovery.

## Threading model

### Android
- **Main thread** — Activity launches projection consent + starts service.
- **MirrorService bootstrap thread** — connects TCP, sets up encoder + capture.
- **MediaCodec callback thread** (`mirrorx-encoder` HandlerThread) — drains
  output buffers and writes packets. `FramePacketWriter` is `synchronized`.
- **VirtualDisplay** runs in the system server; it renders into the encoder's
  input `Surface` automatically.

### Desktop
- **Main thread** — owns the winit event loop + wgpu surface (to be wired in).
- **Tokio multi-thread runtime** (`mirrorx-net` pool) — TCP listener, packet
  parsing, decoder feeding. Decoded frames cross into the main thread via a
  channel.

## Module boundaries

| Concern               | Android                              | Desktop                              |
|-----------------------|--------------------------------------|--------------------------------------|
| Config                | `core/MirrorConfig.kt`               | `config.rs`                          |
| Capture source        | `capture/*`                          | —                                    |
| Encode                | `encoder/*` (MediaCodec)             | —                                    |
| Decode                | —                                    | `decoder.rs` (ffmpeg-next)           |
| Transport             | `transport/StreamServer.kt`          | `transport.rs`                       |
| Framing               | `transport/FramePacketWriter.kt`     | `protocol.rs`                        |
| Present               | —                                    | `renderer/*` (winit + wgpu)          |
| Tunnel                | (relies on `adb reverse`)            | `adb.rs`                             |

## Quality presets

| Preset       | Codec | Max edge | FPS | Bitrate    |
|--------------|-------|----------|-----|------------|
| performance  | H.264 | 1280     | 60  | 8 Mbps     |
| balanced ⭐   | H.264 | 1920     | 60  | 16 Mbps    |
| ultra        | H.265 | 2560     | 60  | 24 Mbps    |
