//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17/D26 native GL host images narrow to a backend-owned frame visitor and upload through glow on the owning thread
//! Dynamic host-image upload for native GL. The source lends its current RGBA8 frame only for the
//! duration of one callback. The renderer validates and uploads inside that callback, so frame bytes
//! cannot escape their owner and the source can release or replace storage immediately afterwards.

use std::sync::Arc;

use flight_host::{HostImageSource, ProviderRef};

use crate::upload_gl_texture_data;

/// A host image whose current RGBA8 frame can change without replacing its `HostImageSource`.
pub trait GlExternalImageSource: Send + Sync {
    /// Visits the current frame synchronously. A `true` result promises that the visitor was called
    /// once; `false` means no frame is currently available. The borrowed bytes never escape this
    /// call. The visitor must not call back into the source or its owning video host.
    fn with_current_rgba8_frame(&self, visitor: &mut dyn FnMut(u32, u32, &[u8])) -> bool;
}

/// Wraps a dynamic GL image source as the host-vocabulary handle a provider supplies.
// flight-lint: allow(conform-extra) D26/D17: the handle constructor for the approved dynamic GL image payload
pub fn create_gl_external_host_image_source(
    provider: ProviderRef,
    source: Arc<dyn GlExternalImageSource>,
) -> HostImageSource {
    return HostImageSource {
        provider,
        handle: Arc::new(source),
    };
}

pub(crate) fn get_gl_external_image_source(
    source: &HostImageSource,
) -> Option<Arc<dyn GlExternalImageSource>> {
    return source
        .handle
        .downcast_ref::<Arc<dyn GlExternalImageSource>>()
        .cloned();
}

/// Uploads one valid current RGBA8 frame. Zero extents, overflow, an inexact byte length, a missing
/// frame, or a source that does not make exactly one visit return `false` without advancing caller
/// cache state. A contract-violating second visit can follow an already completed first upload, but
/// still returns `false` so the caller retries rather than accepting the frame version.
// flight-lint: allow(conform-extra) D17: native GL validates and consumes the backend-owned frame inside its non-escaping visitor
pub fn try_upload_gl_external_image_source(
    gl: &glow::Context,
    target: u32,
    source: &dyn GlExternalImageSource,
    premultiply_alpha: bool,
    internal_format: Option<u32>,
) -> bool {
    let mut visits = 0_u32;
    let mut uploaded = false;
    let available = source.with_current_rgba8_frame(&mut |width, height, pixels| {
        visits = visits.saturating_add(1);
        if visits != 1 || width == 0 || height == 0 {
            return;
        }
        let Some(length) = width
            .checked_mul(height)
            .and_then(|value| value.checked_mul(4))
            .and_then(|value| usize::try_from(value).ok())
        else {
            return;
        };
        if pixels.len() != length {
            return;
        }
        if premultiply_alpha {
            let mut premultiplied = pixels.to_vec();
            for rgba in premultiplied.chunks_exact_mut(4) {
                let alpha = u16::from(rgba[3]);
                rgba[0] = ((u16::from(rgba[0]) * alpha + 127) / 255) as u8;
                rgba[1] = ((u16::from(rgba[1]) * alpha + 127) / 255) as u8;
                rgba[2] = ((u16::from(rgba[2]) * alpha + 127) / 255) as u8;
            }
            upload_gl_texture_data(
                gl,
                target,
                width,
                height,
                &premultiplied,
                internal_format,
            );
        } else {
            upload_gl_texture_data(gl, target, width, height, pixels, internal_format);
        }
        uploaded = true;
    });
    return available && visits == 1 && uploaded;
}
