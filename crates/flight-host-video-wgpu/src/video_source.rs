use std::sync::Arc;
use std::time::Instant;

use flight_render_wgpu::{WgpuExternalCopyError, WgpuExternalImageSource};

use crate::playback_session::{
    get_video_session_current_frame_index, get_video_session_height, get_video_session_width,
    is_video_session_ready,
};
use crate::types::WgpuVideoSession;

pub(crate) struct WgpuVideoExternalSource {
    pub(crate) now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub(crate) session: Arc<WgpuVideoSession>,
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
    let Some(frame_index) = get_video_session_current_frame_index(&source.session, (source.now)())
    else {
        return Err(WgpuExternalCopyError::NotReady);
    };
    let decoded = source.session.decoded.read().unwrap();
    let Some(decoded) = decoded.as_ref() else {
        return Err(WgpuExternalCopyError::NotReady);
    };
    let Some(frame) = decoded.frames.get(frame_index) else {
        return Err(WgpuExternalCopyError::NotReady);
    };
    let premultiplied;
    let pixels = if premultiplied_alpha {
        premultiplied = premultiply_rgba(&frame.data);
        premultiplied.as_slice()
    } else {
        frame.data.as_ref()
    };
    let Some(bytes_per_row) = width.checked_mul(4) else {
        return Err(WgpuExternalCopyError::Invalid(
            "native video frame row size overflows".to_string(),
        ));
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
    return Ok(());
}

fn get_wgpu_video_external_source_height(source: &WgpuVideoExternalSource) -> u32 {
    return get_video_session_height(&source.session);
}

fn get_wgpu_video_external_source_width(source: &WgpuVideoExternalSource) -> u32 {
    return get_video_session_width(&source.session);
}

fn is_wgpu_video_external_source_ready(
    source: &WgpuVideoExternalSource,
    width: u32,
    height: u32,
) -> bool {
    return is_video_session_ready(&source.session)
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
