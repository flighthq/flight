use std::sync::Arc;

use flight_render_wgpu::{WgpuExternalCopyError, WgpuExternalImageSource};

pub(crate) struct ImmutableRgbaImageSource {
    pub(crate) height: u32,
    pub(crate) pixels: Arc<[u8]>,
    pub(crate) width: u32,
}

impl WgpuExternalImageSource for ImmutableRgbaImageSource {
    fn copy_to_texture(
        &self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        origin: wgpu::Origin3d,
        premultiplied_alpha: bool,
        width: u32,
        height: u32,
    ) -> Result<(), WgpuExternalCopyError> {
        if width != self.width || height != self.height || width == 0 || height == 0 {
            return Err(WgpuExternalCopyError::Invalid(
                "native image copies require the completed image extent".to_string(),
            ));
        }
        let premultiplied;
        let pixels = if premultiplied_alpha {
            premultiplied = premultiply_rgba(&self.pixels);
            premultiplied.as_slice()
        } else {
            &self.pixels
        };
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin,
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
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
        return self.height;
    }

    fn is_ready(&self, width: u32, height: u32) -> bool {
        return width == self.width && height == self.height && width != 0 && height != 0;
    }

    fn width(&self) -> u32 {
        return self.width;
    }
}

fn premultiply_rgba(pixels: &[u8]) -> Vec<u8> {
    let mut out = pixels.to_vec();
    for pixel in out.chunks_exact_mut(4) {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    return out;
}
