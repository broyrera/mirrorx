//! GPU texture that holds a YUV420 frame as three separate Y/U/V R8 textures.
//! The render pipeline samples all three and does YUV → RGB conversion in a
//! fragment shader.

use wgpu::*;

pub struct FrameTexture {
    pub y: Texture,
    pub u: Texture,
    pub v: Texture,
    pub y_view: TextureView,
    pub u_view: TextureView,
    pub v_view: TextureView,
    pub width: u32,
    pub height: u32,
}

impl FrameTexture {
    pub fn new(device: &Device, width: u32, height: u32) -> Self {
        let (y, y_view) = make_plane(device, "frame.y", width, height);
        let (u, u_view) = make_plane(device, "frame.u", width / 2, height / 2);
        let (v, v_view) = make_plane(device, "frame.v", width / 2, height / 2);
        Self { y, u, v, y_view, u_view, v_view, width, height }
    }

    pub fn upload(
        &self,
        queue: &Queue,
        y: &[u8], y_stride: usize,
        u: &[u8], u_stride: usize,
        v: &[u8], v_stride: usize,
    ) {
        write_plane(queue, &self.y, y, y_stride, self.width, self.height);
        write_plane(queue, &self.u, u, u_stride, self.width / 2, self.height / 2);
        write_plane(queue, &self.v, v, v_stride, self.width / 2, self.height / 2);
    }
}

fn make_plane(device: &Device, label: &str, w: u32, h: u32) -> (Texture, TextureView) {
    let tex = device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::R8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = tex.create_view(&TextureViewDescriptor::default());
    (tex, view)
}

fn write_plane(queue: &Queue, tex: &Texture, data: &[u8], stride: usize, w: u32, h: u32) {
    queue.write_texture(
        TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        data,
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(stride as u32),
            rows_per_image: Some(h),
        },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}
