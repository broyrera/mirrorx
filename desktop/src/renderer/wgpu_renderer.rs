//! Windowed wgpu renderer. Owns the surface, swap chain, sampler, BT.709 YUV→RGB
//! fragment pipeline, and a single `FrameTexture` that gets re-uploaded each
//! frame from the decoder.
//!
//! Status: scaffold. `init_surface` + `render` are wired but the actual pipeline
//! (shader module, bind group, draw call) is intentionally left to fill in once
//! the decoder is producing frames end-to-end. See docs/desktop-renderer.md.

use wgpu::*;

pub struct WgpuRenderer {
    pub instance: Instance,
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,
}

impl WgpuRenderer {
    pub fn new() -> Self {
        let instance = Instance::new(&InstanceDescriptor {
            backends: Backends::PRIMARY,
            ..Default::default()
        });
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .expect("no compatible adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("mirrorx.device"),
            required_features: Features::empty(),
            required_limits: Limits::default(),
            memory_hints: MemoryHints::Performance,
            trace: Trace::Off,
        }))
        .expect("device request");
        Self { instance, adapter, device, queue }
    }
}
