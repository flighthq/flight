use flight_host_video_native::NativeVideoHost;

/// A native video playback owner producing WGPU external-image sources.
pub struct WgpuVideoHost {
    pub(crate) core: NativeVideoHost,
}
