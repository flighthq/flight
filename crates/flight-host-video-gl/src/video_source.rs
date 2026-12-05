use std::sync::Arc;

use flight_host_video_native::{
    NativeVideoFrameSource, with_native_video_frame_source_rgba8_frame,
};
use flight_render_gl::GlExternalImageSource;

pub(crate) struct GlVideoExternalSource {
    pub(crate) source: Arc<NativeVideoFrameSource>,
}

impl GlExternalImageSource for GlVideoExternalSource {
    fn with_current_rgba8_frame(&self, visitor: &mut dyn FnMut(u32, u32, &[u8])) -> bool {
        return with_native_video_frame_source_rgba8_frame(&self.source, visitor);
    }
}
