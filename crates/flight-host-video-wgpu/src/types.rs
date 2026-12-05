use flight_host_video_native::NativeVideoHost;

/// A native Y4M playback owner producing WGPU external-image sources.
pub struct WgpuVideoHost {
    pub(crate) core: NativeVideoHost,
}
