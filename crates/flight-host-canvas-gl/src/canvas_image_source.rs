use std::sync::Arc;

use flight_host::HostImageSource;
use flight_host_canvas::read_native_canvas_image_source_pixels;
use flight_render_gl::GlExternalImageSource;

// A native canvas surface lent live to GL: each upload visits the surface's current pixels.
pub(crate) struct GlCanvasExternalSource {
    pub(crate) source: Arc<HostImageSource>,
}

impl GlExternalImageSource for GlCanvasExternalSource {
    // The pixels are a copy taken for this visit, so the canvas is never locked while GL uploads.
    fn with_current_rgba8_frame(&self, visitor: &mut dyn FnMut(u32, u32, &[u8])) -> bool {
        let mut pixels = Vec::new();
        let Some((width, height)) =
            read_native_canvas_image_source_pixels(&mut pixels, &self.source)
        else {
            return false;
        };
        visitor(width, height, &pixels);
        return true;
    }
}
