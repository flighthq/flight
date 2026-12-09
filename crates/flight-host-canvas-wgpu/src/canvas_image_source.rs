use std::sync::Arc;

use flight_host::HostImageSource;
use flight_host_canvas::{
    get_native_canvas_image_source_extent, read_native_canvas_image_source_pixels,
};
use flight_render_wgpu::{WgpuExternalCopyError, WgpuExternalImageSource};

// A native canvas surface lent live to WGPU: each copy reads the surface's current pixels.
pub(crate) struct WgpuCanvasExternalSource {
    pub(crate) source: Arc<HostImageSource>,
}

// Straight RGBA to premultiplied RGBA in place, rounding to nearest.
fn premultiply_rgba(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

impl WgpuExternalImageSource for WgpuCanvasExternalSource {
    // A destroyed surface, or one whose extent no longer matches the image, is not ready: the
    // renderer keeps its previous texture and retries.
    fn copy_to_texture(
        &self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        origin: wgpu::Origin3d,
        premultiplied_alpha: bool,
        width: u32,
        height: u32,
    ) -> Result<(), WgpuExternalCopyError> {
        let mut pixels = Vec::new();
        let Some(extent) = read_native_canvas_image_source_pixels(&mut pixels, &self.source) else {
            return Err(WgpuExternalCopyError::NotReady);
        };
        if extent != (width, height) || width == 0 || height == 0 {
            return Err(WgpuExternalCopyError::NotReady);
        }
        if premultiplied_alpha {
            premultiply_rgba(&mut pixels);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin,
                aspect: wgpu::TextureAspect::All,
            },
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        return Ok(());
    }

    fn height(&self) -> u32 {
        return get_native_canvas_image_source_extent(&self.source).map_or(0, |(_, height)| height);
    }

    fn is_ready(&self, width: u32, height: u32) -> bool {
        return get_native_canvas_image_source_extent(&self.source) == Some((width, height));
    }

    fn width(&self) -> u32 {
        return get_native_canvas_image_source_extent(&self.source).map_or(0, |(width, _)| width);
    }
}
