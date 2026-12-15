use std::sync::Arc;

use flight_buffer::Blob;
use flight_host::{HostImageSource, ProviderRef};
use flight_host_video_native::{
    NativeVideoSourceFactory, create_native_video_blob,
    create_native_video_host_with_stream_codecs, destroy_native_video_host,
    get_native_video_host_capability, get_native_video_host_provider,
    is_native_video_host_destroyed, set_native_video_host_current_time,
};
use flight_render_gl::{GlExternalImageSource, create_gl_external_host_image_source};
use flight_video::HostVideoCapability;
use flight_video_codec::VideoStreamCodecRegistration;

use crate::types::GlVideoHost;
use crate::video_source::GlVideoExternalSource;

/// Copies bytes into a readable Blob accepted by this owner's bounded object-URL path.
pub fn create_gl_video_blob(
    host: &GlVideoHost,
    mime_type: &str,
    bytes: &[u8],
) -> Option<Arc<Blob>> {
    return create_native_video_blob(&host.core, mime_type, bytes);
}

/// Creates one bounded native video playback owner with GL external-image payloads. It plays Y4M
/// and AV1, VP8 or VP9 streams in IVF, WebM, Ogg or MP4.
pub fn create_gl_video_host() -> GlVideoHost {
    return create_gl_video_host_with_stream_codecs(&[]);
}

/// Creates a GL video owner like `create_gl_video_host` whose stream registry also holds what
/// each of `registrations` adds, such as an installed platform decoder for `avc1` or `hvc1`. Each
/// runs once, here, in order; a later registration replaces an earlier or built-in entry with the
/// same key.
pub fn create_gl_video_host_with_stream_codecs(
    registrations: &[VideoStreamCodecRegistration],
) -> GlVideoHost {
    let source_factory: NativeVideoSourceFactory = Arc::new(|provider, source| {
        let external: Arc<dyn GlExternalImageSource> = Arc::new(GlVideoExternalSource { source });
        return create_gl_external_host_image_source(provider, external);
    });
    return GlVideoHost {
        core: create_native_video_host_with_stream_codecs("gl", source_factory, &|registry| {
            for registration in registrations {
                registration(registry);
            }
        }),
    };
}

/// Invalidates retained callbacks and releases every live decoded session exactly once.
pub fn destroy_gl_video_host(host: &mut GlVideoHost) {
    destroy_native_video_host(&mut host.core);
}

/// The video playback capability borrowed from the live owner.
pub fn get_gl_video_host_capability(host: &GlVideoHost) -> &HostVideoCapability {
    return get_native_video_host_capability(&host.core);
}

/// The provider identity shared by the capability and all elements it creates.
pub fn get_gl_video_host_provider(host: &GlVideoHost) -> &ProviderRef {
    return get_native_video_host_provider(&host.core);
}

/// Whether the owner, its callbacks and all decoded sessions have been invalidated.
pub fn is_gl_video_host_destroyed(host: &GlVideoHost) -> bool {
    return is_native_video_host_destroyed(&host.core);
}

/// Selects a frame time for a live source owned by this host.
// flight-lint: allow(f64) D1: host video current time is canonical JS-number seconds
pub fn set_gl_video_host_current_time(
    host: &GlVideoHost,
    source: &Arc<HostImageSource>,
    value: f64,
) -> bool {
    return set_native_video_host_current_time(&host.core, source, value);
}
