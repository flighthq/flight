//! flight-compiler: rust-only

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use flight_audio::{
    AudioBuffer, HostAudioCodecCapability, HostAudioDecodeCapabilities,
    HostAudioDecodeFormatCapability, get_audio_mime_type_essence, get_audio_mime_type_parameter,
};
use flight_entity::Ref;
use flight_host::ProviderRef;
use flight_stream::{AbortSignal, is_abort_signal_aborted};

use crate::mediacodec_api::MediaCodecAudioApi;
use crate::types::*;

pub(crate) struct MediaCodecAudioDecodeFailure {
    pub(crate) message: &'static str,
    pub(crate) reason: MediaCodecAudioDecodeExplanationReason,
}

/// What a decode re-reads between samples, so dispose and abort end it promptly.
pub(crate) struct MediaCodecAudioWatch<'a> {
    pub(crate) signal: Option<&'a AbortSignal>,
    pub(crate) state: &'a MediaCodecAudioHostState,
}

fn create_decode_slot(
    api: &MediaCodecAudioApi,
    state: &Arc<MediaCodecAudioHostState>,
    options: &MediaCodecAudioHostOptions,
    provider: &ProviderRef,
    format: MediaCodecAudioFormat,
) -> HostAudioDecodeFormatCapability {
    let api = *api;
    let state = state.clone();
    let options = options.clone();
    return HostAudioDecodeFormatCapability {
        provider: provider.clone(),
        decode: Arc::new(move |bytes, signal| {
            let state = state.clone();
            let options = options.clone();
            return Box::pin(async move {
                // A poisoned byte handle was mid-write when its writer panicked; fail closed.
                let bytes = bytes.read().ok()?;
                return decode_with_parts(
                    &api,
                    &state,
                    &options,
                    &bytes,
                    Some(format),
                    Some(&signal),
                )
                .ok();
            });
        }),
    };
}

/// Creates an AAC decode host over a loaded MediaCodec, or `None` when `options` are out of
/// range (`explain_mediacodec_audio_host_options` says which). The `aac` and `mp4` slots are
/// filled only when the device has a MediaCodec AAC decoder, so on one without it the slots stay
/// empty and a caller's other providers take those types.
pub fn create_mediacodec_audio_host(
    api: &MediaCodecAudioApi,
    options: Option<&MediaCodecAudioHostOptions>,
) -> Option<MediaCodecAudioHost> {
    let options = options
        .cloned()
        .unwrap_or_else(create_mediacodec_audio_host_options);
    if validate_options(&options).is_err() {
        return None;
    }
    let provider: ProviderRef = Arc::new(MediaCodecAudioHostProvider);
    let state = Arc::new(MediaCodecAudioHostState {
        alive: AtomicBool::new(true),
    });
    let available = crate::mediacodec_audio_decoder::has_mediacodec_aac_decoder(api);
    let codec = {
        let state = state.clone();
        HostAudioCodecCapability {
            can_play_type: Arc::new(move |mime_type| {
                return available && can_play_with_parts(&state, mime_type);
            }),
            provider: provider.clone(),
        }
    };
    let slot = |format| {
        return available.then(|| create_decode_slot(api, &state, &options, &provider, format));
    };
    let decode = HostAudioDecodeCapabilities {
        aac: slot(MediaCodecAudioFormat::Aac),
        flac: None,
        mp3: None,
        mp4: slot(MediaCodecAudioFormat::Mp4),
        ogg: None,
        wav: None,
        webm: None,
    };
    return Some(MediaCodecAudioHost {
        api: *api,
        codec,
        decode,
        options,
        provider,
        state,
    });
}

/// Default bounded-service limits: 32 channels, 64 Mi decoded samples (256 MiB of f32 storage)
/// and 256 MiB of encoded input.
pub fn create_mediacodec_audio_host_options() -> MediaCodecAudioHostOptions {
    return MediaCodecAudioHostOptions {
        max_channels: 32,
        max_decoded_samples: 64 * 1024 * 1024,
        max_encoded_bytes: 256 * 1024 * 1024,
    };
}

fn can_play_with_parts(state: &MediaCodecAudioHostState, mime_type: &str) -> bool {
    if !state.alive.load(Ordering::Acquire) {
        return false;
    }
    if resolve_mediacodec_audio_format(mime_type).is_none() {
        return false;
    }
    let Some(codecs) = get_audio_mime_type_parameter(mime_type, "codecs") else {
        return true;
    };
    return codecs.split(',').all(|codec| {
        let codec = codec.trim().to_lowercase();
        return codec == "mp4a" || codec.starts_with("mp4a.40.");
    });
}

pub(crate) fn check_mediacodec_audio_watch(
    watch: &MediaCodecAudioWatch<'_>,
) -> Result<(), MediaCodecAudioDecodeFailure> {
    if !watch.state.alive.load(Ordering::Acquire) {
        return Err(MediaCodecAudioDecodeFailure {
            message: "the MediaCodec audio host has been disposed",
            reason: MediaCodecAudioDecodeExplanationReason::Disposed,
        });
    }
    if watch.signal.is_some_and(is_abort_signal_aborted) {
        return Err(MediaCodecAudioDecodeFailure {
            message: "the abort signal fired before the decode completed",
            reason: MediaCodecAudioDecodeExplanationReason::Aborted,
        });
    }
    return Ok(());
}

/// Decodes AAC (ADTS) or MP4/M4A audio bytes through MediaCodec, routing by the MIME
/// essence `flight-audio`'s decode slots use. Returns `None` for an unknown type, unreadable input, an exceeded limit, an aborted signal or a disposed host;
/// `explain_mediacodec_audio_host_decode` distinguishes the reason.
pub fn decode_audio_with_mediacodec_audio_host(
    host: &MediaCodecAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> Option<Ref<AudioBuffer>> {
    let format = resolve_mediacodec_audio_format(mime_type);
    return decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal).ok();
}

fn decode_with_parts(
    api: &MediaCodecAudioApi,
    state: &MediaCodecAudioHostState,
    options: &MediaCodecAudioHostOptions,
    bytes: &[u8],
    format: Option<MediaCodecAudioFormat>,
    signal: Option<&AbortSignal>,
) -> Result<Ref<AudioBuffer>, MediaCodecAudioDecodeFailure> {
    let watch = MediaCodecAudioWatch { signal, state };
    check_mediacodec_audio_watch(&watch)?;
    let fail = |reason, message| {
        return Err(MediaCodecAudioDecodeFailure { message, reason });
    };
    let Some(format) = format else {
        return fail(
            MediaCodecAudioDecodeExplanationReason::UnsupportedMimeType,
            "the audio MIME type names no container this host decodes",
        );
    };
    if bytes.is_empty() {
        return fail(
            MediaCodecAudioDecodeExplanationReason::EmptyInput,
            "encoded audio input is empty",
        );
    }
    if bytes.len() > options.max_encoded_bytes || u32::try_from(bytes.len()).is_err() {
        return fail(
            MediaCodecAudioDecodeExplanationReason::InputTooLarge,
            "encoded audio input exceeds the host limit",
        );
    }
    // A panic inside the platform binding fails the decode closed instead of unwinding through
    // the caller's executor.
    let decoded = catch_unwind(AssertUnwindSafe(|| {
        return crate::mediacodec_audio_decoder::decode_mediacodec_audio(
            api, options, bytes, format, &watch,
        );
    }));
    return decoded.unwrap_or_else(|_| {
        return fail(
            MediaCodecAudioDecodeExplanationReason::DecodeFailed,
            "the MediaCodec decode panicked",
        );
    });
}

/// Makes the host and every retained capability callback fail closed: later decodes resolve to
/// `None`, a decode in progress stops at its next sample, and `can_play_type` answers `false`.
/// The NDK media library itself stays loaded for the process. Disposing twice is a no-op, and dropping
/// the host disposes it.
pub fn dispose_mediacodec_audio_host(host: &mut MediaCodecAudioHost) {
    host.state.alive.store(false, Ordering::Release);
}

/// Re-runs the bounded decode and reports why the matching direct or capability call returns
/// `None`, or `Ready` when it succeeds. Nothing is retained.
pub fn explain_mediacodec_audio_host_decode(
    host: &MediaCodecAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> MediaCodecAudioDecodeExplanation {
    let format = resolve_mediacodec_audio_format(mime_type);
    return match decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal) {
        Ok(_) => MediaCodecAudioDecodeExplanation {
            message: String::new(),
            reason: MediaCodecAudioDecodeExplanationReason::Ready,
        },
        Err(failure) => MediaCodecAudioDecodeExplanation {
            message: failure.message.to_string(),
            reason: failure.reason,
        },
    };
}

/// Reports why `create_mediacodec_audio_host` rejects `options`, or `Valid` when it accepts
/// them.
pub fn explain_mediacodec_audio_host_options(
    options: &MediaCodecAudioHostOptions,
) -> MediaCodecAudioHostOptionsExplanation {
    return match validate_options(options) {
        Ok(()) => MediaCodecAudioHostOptionsExplanation {
            message: String::new(),
            reason: MediaCodecAudioHostOptionsExplanationReason::Valid,
        },
        Err((reason, message)) => MediaCodecAudioHostOptionsExplanation {
            message: message.to_string(),
            reason,
        },
    };
}

/// Borrowed playability query: `true` for an AAC or MP4 audio MIME type whose `codecs`, if given,
/// are all AAC (`mp4a.40.*`), while the host is live and the device has an AAC decoder.
pub fn get_mediacodec_audio_host_codec_capability(
    host: &MediaCodecAudioHost,
) -> &HostAudioCodecCapability {
    return &host.codec;
}

/// Borrowed decode capabilities: the `aac` and `mp4` slots when the device has an AAC decoder,
/// every slot empty otherwise. Retained callbacks fail closed after the host is disposed.
pub fn get_mediacodec_audio_host_decode_capabilities(
    host: &MediaCodecAudioHost,
) -> &HostAudioDecodeCapabilities {
    return &host.decode;
}

/// The provider identity every capability this host fills carries.
pub fn get_mediacodec_audio_host_provider(host: &MediaCodecAudioHost) -> &ProviderRef {
    return &host.provider;
}

/// Whether the host has been disposed, explicitly or by drop of the owner.
pub fn is_mediacodec_audio_host_disposed(host: &MediaCodecAudioHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

/// The container a MIME type routes to, by the essence aliases `flight-audio`'s decode slots use,
/// or `None` for a type this host does not decode.
pub fn resolve_mediacodec_audio_format(mime_type: &str) -> Option<MediaCodecAudioFormat> {
    return match get_audio_mime_type_essence(mime_type).as_str() {
        "audio/aac" | "audio/aacp" => Some(MediaCodecAudioFormat::Aac),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => Some(MediaCodecAudioFormat::Mp4),
        _ => None,
    };
}

fn validate_options(
    options: &MediaCodecAudioHostOptions,
) -> Result<(), (MediaCodecAudioHostOptionsExplanationReason, &'static str)> {
    if !(1..=MAX_AUDIO_BUFFER_CHANNELS).contains(&options.max_channels) {
        return Err((
            MediaCodecAudioHostOptionsExplanationReason::MaxChannelsOutOfRange,
            "max_channels must be from 1 to 32",
        ));
    }
    if options.max_decoded_samples == 0 {
        return Err((
            MediaCodecAudioHostOptionsExplanationReason::MaxDecodedSamplesZero,
            "max_decoded_samples must be greater than zero",
        ));
    }
    if options.max_encoded_bytes == 0 {
        return Err((
            MediaCodecAudioHostOptionsExplanationReason::MaxEncodedBytesZero,
            "max_encoded_bytes must be greater than zero",
        ));
    }
    return Ok(());
}

impl Drop for MediaCodecAudioHost {
    fn drop(&mut self) {
        return dispose_mediacodec_audio_host(self);
    }
}

pub(crate) const MAX_AUDIO_BUFFER_CHANNELS: usize = 32;
