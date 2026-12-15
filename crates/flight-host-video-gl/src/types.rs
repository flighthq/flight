use flight_host_video_native::NativeVideoHost;

/// A native video playback owner producing GL external-image sources.
pub struct GlVideoHost {
    pub(crate) core: NativeVideoHost,
}
