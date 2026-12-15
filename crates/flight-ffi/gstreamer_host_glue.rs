// This file is included in the feature's generated host section.
// The GStreamer stream codec registration and availability query. The GStreamer function table
// never crosses C: the creator and the query each load it, which is idempotent. A registration
// crosses as an owned opaque pointer the GL and WGPU video owners borrow.

#[doc = "flight-ffi section|FLIGHT_HOST_GSTREAMER"]
#[doc = "flight-ffi contract|Loads an installed GStreamer (with its libav or other decoder plugins) and returns an owned stream codec registration that adds its H.264 (avc1) and H.265 (hvc1) decoders to a video owner's stream registry; pass it to flight_create_gl_video_host_with_stream_codecs or flight_create_wgpu_video_host_with_stream_codecs, which borrow it, and release it with flight_free_gstreamer_video_stream_codec_registration. An owner keeps the decoders it registered after the registration is freed. Returns NULL when GStreamer cannot be loaded (flight_explain_gstreamer_api says why) or on a contained panic. A codec with no installed decoder fails its stream when it opens."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gstreamer_video_stream_codec_registration|std::ffi::c_void"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gstreamer_video_stream_codec_registration()
-> *mut std::ffi::c_void {
    return std::panic::catch_unwind(flight_host_gstreamer_codecs::create_gstreamer_video_stream_codec_registration)
        .ok()
        .flatten()
        .map_or(std::ptr::null_mut(), |registration| {
            Box::into_raw(Box::new(registration)).cast::<std::ffi::c_void>()
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_GSTREAMER"]
#[doc = "flight-ffi contract|Returns why GStreamer cannot be loaded, or 0 when it loads: 0 Ready, 1 CoreLibraryMissing (no libgstreamer-1.0), 2 AppLibraryMissing (no libgstapp-1.0), 3 EntryPointMissing, 4 InitializationFailed; 4294967295 for a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_gstreamer_api() -> u32 {
    return std::panic::catch_unwind(flight_host_gstreamer_codecs::explain_gstreamer_api)
        .map_or(u32::MAX, |reason| reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_GSTREAMER"]
#[doc = "flight-ffi contract|Releases an owned GStreamer stream codec registration. Owners created with it keep their decoders. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gstreamer_video_stream_codec_registration(ptr: *mut std::ffi::c_void) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(
                ptr.cast::<flight_video_codec::VideoStreamCodecRegistration>(),
            ));
        }
    }
}
