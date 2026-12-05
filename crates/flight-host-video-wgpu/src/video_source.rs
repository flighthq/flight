use std::sync::Arc;

use flight_host_video_native::{
    NativeVideoFrameSource, get_native_video_frame_source_height,
    get_native_video_frame_source_width, is_native_video_frame_source_ready,
    with_native_video_frame_source_rgba8_frame,
};
use flight_render_wgpu::{WgpuExternalCopyError, WgpuExternalImageSource};

pub(crate) struct WgpuVideoExternalSource {
    pub(crate) source: Arc<NativeVideoFrameSource>,
}

fn copy_wgpu_video_external_source(
    source: &WgpuVideoExternalSource,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    origin: wgpu::Origin3d,
    premultiplied_alpha: bool,
    width: u32,
    height: u32,
) -> Result<(), WgpuExternalCopyError> {
    if width != get_wgpu_video_external_source_width(source)
        || height != get_wgpu_video_external_source_height(source)
        || width == 0
        || height == 0
    {
        return Err(WgpuExternalCopyError::NotReady);
    }
    let Some(bytes_per_row) = width.checked_mul(4) else {
        return Err(WgpuExternalCopyError::Invalid(
            "native video frame row size overflows".to_string(),
        ));
    };
    let mut copied = false;
    let available = with_native_video_frame_source_rgba8_frame(
        &source.source,
        &mut |frame_width, frame_height, pixels| {
            if frame_width != width || frame_height != height {
                return;
            }
            let premultiplied;
            let pixels = if premultiplied_alpha {
                premultiplied = premultiply_rgba(pixels);
                premultiplied.as_slice()
            } else {
                pixels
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
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
            copied = true;
        },
    );
    return if available && copied {
        Ok(())
    } else {
        Err(WgpuExternalCopyError::NotReady)
    };
}

fn get_wgpu_video_external_source_height(source: &WgpuVideoExternalSource) -> u32 {
    return get_native_video_frame_source_height(&source.source);
}

fn get_wgpu_video_external_source_width(source: &WgpuVideoExternalSource) -> u32 {
    return get_native_video_frame_source_width(&source.source);
}

fn is_wgpu_video_external_source_ready(
    source: &WgpuVideoExternalSource,
    width: u32,
    height: u32,
) -> bool {
    return is_native_video_frame_source_ready(&source.source)
        && width != 0
        && height != 0
        && width == get_wgpu_video_external_source_width(source)
        && height == get_wgpu_video_external_source_height(source);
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

impl WgpuExternalImageSource for WgpuVideoExternalSource {
    fn copy_to_texture(
        &self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        origin: wgpu::Origin3d,
        premultiplied_alpha: bool,
        width: u32,
        height: u32,
    ) -> Result<(), WgpuExternalCopyError> {
        return copy_wgpu_video_external_source(
            self,
            queue,
            texture,
            origin,
            premultiplied_alpha,
            width,
            height,
        );
    }

    fn height(&self) -> u32 {
        return get_wgpu_video_external_source_height(self);
    }

    fn is_ready(&self, width: u32, height: u32) -> bool {
        return is_wgpu_video_external_source_ready(self, width, height);
    }

    fn width(&self) -> u32 {
        return get_wgpu_video_external_source_width(self);
    }
}
