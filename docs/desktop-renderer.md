# Desktop decoder + renderer

## End-to-end goal

```
TCP bytes → protocol::read_packet → Decoder::feed
                                       │
                                       ↓
                                  DecodedFrame (YUV420)
                                       │
                                       ↓
                                 FrameTexture::upload
                                       │
                                       ↓
                          wgpu draw call (YUV → RGB shader)
                                       │
                                       ↓
                                  Surface present
```

Today the network side parses packets and logs them. The decoder, renderer,
and the channel between them are scaffolded but not yet wired into `app::run`.

## Why FFmpeg, not the platform decoder

- **Cross-platform.** Same code on Windows, macOS, Linux.
- **H.265 support.** Native Windows H.265 needs a paid Microsoft codec on
  some SKUs; FFmpeg ships its own.
- **Hardware accel later.** `AV_HWDEVICE_TYPE_*` lets us upgrade to D3D11 /
  VideoToolbox / VAAPI without changing call sites.

## Why wgpu

We need GPU upload of three R8 planes (Y, U, V) and a single full-screen
quad with a fragment shader doing BT.709 limited-range YUV → RGB. wgpu gives
us that on Vulkan/Metal/DX12/GL with one code path.

The renderer currently exposes `WgpuRenderer::new()` (instance + adapter +
device + queue) and `FrameTexture` (3-plane YUV storage). To finish:

1. Open a winit window in `main.rs` (ApplicationHandler from winit 0.30).
2. `instance.create_surface(&window)` then `surface.configure(...)`.
3. Load WGSL shader (vertex passthrough, fragment YUV→RGB).
4. Build `BindGroupLayout` with 3 textures + 1 sampler.
5. Each redraw: pull latest `DecodedFrame` from channel,
   `FrameTexture::upload`, draw to swapchain texture.

## YUV → RGB conversion

For BT.709 limited range (the default from Android MediaCodec):

```wgsl
let y = (textureSample(t_y, s, uv).r - 16.0/255.0) * (255.0/219.0);
let u =  textureSample(t_u, s, uv).r - 128.0/255.0;
let v =  textureSample(t_v, s, uv).r - 128.0/255.0;

let r = y + 1.5748 * v;
let g = y - 0.1873 * u - 0.4681 * v;
let b = y + 1.8556 * u;
```

## Latency budget

Targeting < 80 ms glass-to-glass at 60 fps:

| Stage                         | Budget |
|-------------------------------|--------|
| Capture + encode (Android)    | ~16 ms |
| Encoder queue + TCP send      | ~5 ms  |
| ADB tunnel                    | ~3 ms  |
| TCP receive + parse           | ~2 ms  |
| FFmpeg decode                 | ~10 ms |
| GPU upload + draw + present   | ~16 ms |

Anything above this points at: bitrate too high for the encoder queue, GPU
upload going through a slow path (use `Queue::write_texture` for now; later
swap to a persistent mapped buffer), or vsync stalls (use `PresentMode::Mailbox`
or `Immediate` when latency matters more than tearing).
