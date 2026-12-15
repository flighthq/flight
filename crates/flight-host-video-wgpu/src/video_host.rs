use std::sync::Arc;

use flight_buffer::Blob;
use flight_host::ProviderRef;
use flight_host_video_native::{
    NativeVideoSourceFactory, create_native_video_blob,
    create_native_video_host_with_stream_codecs, destroy_native_video_host,
    get_native_video_host_capability, get_native_video_host_provider,
    is_native_video_host_destroyed,
};
use flight_render_wgpu::{WgpuExternalImageSource, create_wgpu_external_host_image_source};
use flight_video::HostVideoCapability;
use flight_video_codec::VideoStreamCodecRegistration;

use crate::types::WgpuVideoHost;
use crate::video_source::WgpuVideoExternalSource;

/// Copies bytes into a readable Blob accepted by this owner's bounded object-URL path.
pub fn create_wgpu_video_blob(
    host: &WgpuVideoHost,
    mime_type: &str,
    bytes: &[u8],
) -> Option<Arc<Blob>> {
    return create_native_video_blob(&host.core, mime_type, bytes);
}

/// Creates one bounded native video playback owner with WGPU external-image payloads. It plays Y4M
/// and AV1, VP8 or VP9 streams in IVF, WebM, Ogg or MP4.
pub fn create_wgpu_video_host() -> WgpuVideoHost {
    return create_wgpu_video_host_with_stream_codecs(&[]);
}

/// Creates a WGPU video owner like `create_wgpu_video_host` whose stream registry also holds what
/// each of `registrations` adds, such as an installed platform decoder for `avc1` or `hvc1`. Each
/// runs once, here, in order; a later registration replaces an earlier or built-in entry with the
/// same key.
pub fn create_wgpu_video_host_with_stream_codecs(
    registrations: &[VideoStreamCodecRegistration],
) -> WgpuVideoHost {
    let source_factory: NativeVideoSourceFactory = Arc::new(|provider, source| {
        let external: Arc<dyn WgpuExternalImageSource> =
            Arc::new(WgpuVideoExternalSource { source });
        return create_wgpu_external_host_image_source(provider, external);
    });
    return WgpuVideoHost {
        core: create_native_video_host_with_stream_codecs("wgpu", source_factory, &|registry| {
            for registration in registrations {
                registration(registry);
            }
        }),
    };
}

/// Invalidates retained callbacks and releases every live decoded session exactly once.
pub fn destroy_wgpu_video_host(host: &mut WgpuVideoHost) {
    destroy_native_video_host(&mut host.core);
}

/// The video playback capability borrowed from the live owner.
pub fn get_wgpu_video_host_capability(host: &WgpuVideoHost) -> &HostVideoCapability {
    return get_native_video_host_capability(&host.core);
}

/// The provider identity shared by the capability and all elements it creates.
pub fn get_wgpu_video_host_provider(host: &WgpuVideoHost) -> &ProviderRef {
    return get_native_video_host_provider(&host.core);
}

/// Whether the owner, its callbacks and all decoded sessions have been invalidated.
pub fn is_wgpu_video_host_destroyed(host: &WgpuVideoHost) -> bool {
    return is_native_video_host_destroyed(&host.core);
}
