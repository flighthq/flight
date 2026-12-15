use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use flight_host::ProviderRef;
use flight_stream::AbortSignal;
use flight_video_codec::{
    DecodedVideo, HostVideoDecodeCapabilities, HostVideoDecodeFormatCapability,
    HostVideoStreamCapability, VideoCodecRegistry, VideoDemuxerFactory, VideoStreamFailureReason,
    create_video_codec_registry, create_video_stream_failure,
};

use crate::decoded_video::{DecodeFailure, DecodeWatch, check_decode_watch, create_decode_failure};
use crate::types::*;

fn create_decode_capabilities(
    state: &Arc<VideoCodecsHostState>,
    options: &VideoCodecsHostOptions,
    provider: &ProviderRef,
) -> HostVideoDecodeCapabilities {
    let streams = HostVideoStreamCapability {
        provider: provider.clone(),
        registry: Arc::new(create_host_stream_registry(state)),
    };
    let state = state.clone();
    let options = options.clone();
    return HostVideoDecodeCapabilities {
        streams: Some(streams),
        y4m: Some(HostVideoDecodeFormatCapability {
            decode: Arc::new(move |bytes, signal| {
                let state = state.clone();
                let options = options.clone();
                return Box::pin(async move {
                    return decode_with_parts(
                        &state,
                        &options,
                        &bytes,
                        "video/x-yuv4mpeg",
                        Some(&signal),
                    )
                    .ok();
                });
            }),
            provider: provider.clone(),
        }),
    };
}

// Every compiled stream codec, with each demuxer wrapped so a retained registry fails closed once
// the host is disposed or dropped.
fn create_host_stream_registry(state: &Arc<VideoCodecsHostState>) -> VideoCodecRegistry {
    let mut registry = create_video_codec_registry();
    register_video_codecs_host_stream_codecs(&mut registry);
    for factory in registry.demuxers.values_mut() {
        let inner: VideoDemuxerFactory = factory.clone();
        let state = state.clone();
        *factory = Arc::new(move |bytes, limits| {
            if !state.alive.load(Ordering::Acquire) {
                return Err(create_video_stream_failure(
                    VideoStreamFailureReason::DecoderFailed,
                    "video-codecs host has been disposed",
                ));
            }
            return inner(bytes, limits);
        });
    }
    return registry;
}

/// Creates a bounded Y4M video-only decode host, or `None` when an option is zero.
pub fn create_video_codecs_host(
    options: Option<&VideoCodecsHostOptions>,
) -> Option<VideoCodecsHost> {
    let options = options
        .cloned()
        .unwrap_or_else(create_video_codecs_host_options);
    if validate_options(&options).is_err() {
        return None;
    }
    let provider: ProviderRef = Arc::new(VideoCodecsHostProvider);
    let state = Arc::new(VideoCodecsHostState {
        alive: AtomicBool::new(true),
    });
    let decode = create_decode_capabilities(&state, &options, &provider);
    return Some(VideoCodecsHost {
        decode,
        options,
        provider,
        state,
    });
}

/// Default limits: 256 MiB encoded input, 256 MiB decoded RGBA, 4,096 frames, 4 KiB headers and
/// 16,384 pixels per dimension.
pub fn create_video_codecs_host_options() -> VideoCodecsHostOptions {
    return VideoCodecsHostOptions {
        max_decoded_bytes: 256 * 1024 * 1024,
        max_encoded_bytes: 256 * 1024 * 1024,
        max_frames: 4_096,
        max_header_bytes: 4 * 1024,
        max_height: 16_384,
        max_width: 16_384,
    };
}

/// Decodes bounded progressive Y4M bytes. Returns `None` for every expected miss; the matching
/// explainer distinguishes the reason.
pub fn decode_video_with_video_codecs_host(
    host: &VideoCodecsHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> Option<DecodedVideo> {
    return decode_with_parts(&host.state, &host.options, bytes, mime_type, signal).ok();
}

fn decode_with_parts(
    state: &VideoCodecsHostState,
    options: &VideoCodecsHostOptions,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> Result<DecodedVideo, DecodeFailure> {
    let watch = DecodeWatch { signal, state };
    check_decode_watch(&watch)?;
    if !is_y4m_mime_type(mime_type) {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::UnsupportedMimeType,
            "video MIME type is not video/x-yuv4mpeg",
        ));
    }
    if bytes.is_empty() {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::EmptyInput,
            "encoded video input is empty",
        ));
    }
    if bytes.len() > options.max_encoded_bytes {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::InputTooLarge,
            "encoded video input exceeds the host limit",
        ));
    }
    let decoded = catch_unwind(AssertUnwindSafe(|| {
        crate::y4m_decoder::decode_y4m(options, bytes, &watch)
    }));
    return decoded.unwrap_or_else(|_| {
        return Err(create_decode_failure(
            VideoCodecsHostDecodeExplanationReason::MalformedInput,
            "the Y4M decoder rejected the input",
        ));
    });
}

/// Makes the host and every retained decode callback fail closed. Disposing twice is a no-op.
pub fn dispose_video_codecs_host(host: &mut VideoCodecsHost) {
    host.state.alive.store(false, Ordering::Release);
}

/// Re-runs the bounded decode and reports why it returns `None`, or `Ready` on success.
pub fn explain_video_codecs_host_decode(
    host: &VideoCodecsHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> VideoCodecsHostDecodeExplanation {
    return match decode_with_parts(&host.state, &host.options, bytes, mime_type, signal) {
        Ok(_) => VideoCodecsHostDecodeExplanation {
            message: String::new(),
            reason: VideoCodecsHostDecodeExplanationReason::Ready,
        },
        Err(failure) => VideoCodecsHostDecodeExplanation {
            message: failure.message.to_string(),
            reason: failure.reason,
        },
    };
}

/// Reports why host construction rejects limits, or `Valid` when it accepts them.
pub fn explain_video_codecs_host_options(
    options: &VideoCodecsHostOptions,
) -> VideoCodecsHostOptionsExplanation {
    return match validate_options(options) {
        Ok(()) => VideoCodecsHostOptionsExplanation {
            message: String::new(),
            reason: VideoCodecsHostOptionsExplanationReason::Valid,
        },
        Err((reason, message)) => VideoCodecsHostOptionsExplanation {
            message: message.to_string(),
            reason,
        },
    };
}

/// Borrowed Y4M decode capability. Retained callbacks fail closed after disposal or drop.
pub fn get_video_codecs_host_decode_capabilities(
    host: &VideoCodecsHost,
) -> &HostVideoDecodeCapabilities {
    return &host.decode;
}

/// The provider identity carried by this host's decode capability.
pub fn get_video_codecs_host_provider(host: &VideoCodecsHost) -> &ProviderRef {
    return &host.provider;
}

/// Whether the host has been disposed explicitly or by drop.
pub fn is_video_codecs_host_disposed(host: &VideoCodecsHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

fn is_y4m_mime_type(mime_type: &str) -> bool {
    return mime_type
        .split(';')
        .next()
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("video/x-yuv4mpeg"));
}

/// Registers every stream demuxer and packet decoder this build compiles in: IVF always, then
/// WebM, Ogg and MP4 demuxers and AV1, VP8 and VP9 decoders as their features allow. AV1 is absent
/// on wasm32.
pub fn register_video_codecs_host_stream_codecs(registry: &mut VideoCodecRegistry) {
    crate::ivf_demuxer::register_ivf_video_demuxer(registry);
    #[cfg(feature = "mp4")]
    crate::mp4_demuxer::register_mp4_video_demuxer(registry);
    #[cfg(feature = "ogg")]
    crate::ogg_demuxer::register_ogg_video_demuxer(registry);
    #[cfg(feature = "webm")]
    crate::webm_demuxer::register_webm_video_demuxer(registry);
    #[cfg(all(feature = "av1", not(target_arch = "wasm32")))]
    crate::av1_packet_decoder::register_av1_video_packet_decoder(registry);
    #[cfg(feature = "vp8")]
    crate::vp8_packet_decoder::register_vp8_video_packet_decoder(registry);
    #[cfg(feature = "vp9")]
    crate::vp9_packet_decoder::register_vp9_video_packet_decoder(registry);
}

fn validate_options(
    options: &VideoCodecsHostOptions,
) -> Result<(), (VideoCodecsHostOptionsExplanationReason, &'static str)> {
    let fields = [
        (
            options.max_decoded_bytes,
            VideoCodecsHostOptionsExplanationReason::MaxDecodedBytesZero,
            "max_decoded_bytes must be at least 1",
        ),
        (
            options.max_encoded_bytes,
            VideoCodecsHostOptionsExplanationReason::MaxEncodedBytesZero,
            "max_encoded_bytes must be at least 1",
        ),
        (
            options.max_frames,
            VideoCodecsHostOptionsExplanationReason::MaxFramesZero,
            "max_frames must be at least 1",
        ),
        (
            options.max_header_bytes,
            VideoCodecsHostOptionsExplanationReason::MaxHeaderBytesZero,
            "max_header_bytes must be at least 1",
        ),
        (
            options.max_height,
            VideoCodecsHostOptionsExplanationReason::MaxHeightZero,
            "max_height must be at least 1",
        ),
        (
            options.max_width,
            VideoCodecsHostOptionsExplanationReason::MaxWidthZero,
            "max_width must be at least 1",
        ),
    ];
    for (value, reason, message) in fields {
        if value == 0 {
            return Err((reason, message));
        }
    }
    return Ok(());
}

impl Drop for VideoCodecsHost {
    fn drop(&mut self) {
        dispose_video_codecs_host(self);
    }
}
