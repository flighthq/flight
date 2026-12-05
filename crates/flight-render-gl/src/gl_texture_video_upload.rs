//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 video uploads intentionally accept glow Context on the owning GL thread

use flight_image::ImageResource;

use crate::{
    GlImageSourceToken, get_gl_external_image_source, try_upload_gl_external_image_source,
    upload_gl_texture_element,
};

/// Uploads one changed video frame in straight-alpha form and returns the accepted image version.
/// Callers that retain a realization must therefore mark it as straight-alpha. The higher-level
/// `bind_gl_video_texture` path instead premultiplies and records a matching realization.
pub fn upload_gl_texture_video_frame(
    gl: &glow::Context,
    image: &ImageResource,
    uploaded_version: u32,
    internal_format: Option<u32>,
) -> u32 {
    if image.version == uploaded_version {
        return uploaded_version;
    }
    if let Some(source) = image
        .source
        .handle
        .as_ref()
        .downcast_ref::<GlImageSourceToken>()
    {
        if !source.ready || source.width == 0 || source.height == 0 {
            return uploaded_version;
        }
        upload_gl_texture_element(gl, glow::TEXTURE_2D, source, internal_format);
        return image.version;
    }
    let Some(source) = get_gl_external_image_source(&image.source) else {
        return uploaded_version;
    };
    return if try_upload_gl_external_image_source(
        gl,
        glow::TEXTURE_2D,
        source.as_ref(),
        false,
        internal_format,
    ) {
        image.version
    } else {
        uploaded_version
    };
}
