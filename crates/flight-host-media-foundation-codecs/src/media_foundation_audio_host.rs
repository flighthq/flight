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

use crate::types::*;

pub(crate) struct MediaFoundationAudioDecodeFailure {
    pub(crate) message: &'static str,
    pub(crate) reason: MediaFoundationAudioDecodeExplanationReason,
}

/// What a decode re-reads between samples, so dispose and abort end it promptly.
pub(crate) struct MediaFoundationAudioWatch<'a> {
    pub(crate) signal: Option<&'a AbortSignal>,
    pub(crate) state: &'a MediaFoundationAudioHostState,
}

fn create_decode_slot(
    api: &MediaFoundationApi,
    state: &Arc<MediaFoundationAudioHostState>,
    options: &MediaFoundationAudioHostOptions,
    provider: &ProviderRef,
    format: MediaFoundationAudioFormat,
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

/// Creates an AAC decode host over a loaded Media Foundation, or `None` when `options` are out of
/// range (`explain_media_foundation_audio_host_options` says which). The `aac` and `mp4` slots are
/// filled only when Media Foundation has an AAC decoder registered, so on a machine without one the
/// slots stay empty and a caller's other providers take those types.
pub fn create_media_foundation_audio_host(
    api: &MediaFoundationApi,
    options: Option<&MediaFoundationAudioHostOptions>,
) -> Option<MediaFoundationAudioHost> {
    let options = options
        .cloned()
        .unwrap_or_else(create_media_foundation_audio_host_options);
    if validate_options(&options).is_err() {
        return None;
    }
    let provider: ProviderRef = Arc::new(MediaFoundationAudioHostProvider);
    let state = Arc::new(MediaFoundationAudioHostState {
        alive: AtomicBool::new(true),
    });
    let available = crate::media_foundation_api::explain_media_foundation_codec(api, "mp4a")
        == MediaFoundationCodecExplanationReason::Ready;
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
        aac: slot(MediaFoundationAudioFormat::Aac),
        flac: None,
        mp3: None,
        mp4: slot(MediaFoundationAudioFormat::Mp4),
        ogg: None,
        wav: None,
        webm: None,
    };
    return Some(MediaFoundationAudioHost {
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
pub fn create_media_foundation_audio_host_options() -> MediaFoundationAudioHostOptions {
    return MediaFoundationAudioHostOptions {
        max_channels: 32,
        max_decoded_samples: 64 * 1024 * 1024,
        max_encoded_bytes: 256 * 1024 * 1024,
    };
}

fn can_play_with_parts(state: &MediaFoundationAudioHostState, mime_type: &str) -> bool {
    if !state.alive.load(Ordering::Acquire) {
        return false;
    }
    if resolve_media_foundation_audio_format(mime_type).is_none() {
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

pub(crate) fn check_media_foundation_audio_watch(
    watch: &MediaFoundationAudioWatch<'_>,
) -> Result<(), MediaFoundationAudioDecodeFailure> {
    if !watch.state.alive.load(Ordering::Acquire) {
        return Err(MediaFoundationAudioDecodeFailure {
            message: "the Media Foundation audio host has been disposed",
            reason: MediaFoundationAudioDecodeExplanationReason::Disposed,
        });
    }
    if watch.signal.is_some_and(is_abort_signal_aborted) {
        return Err(MediaFoundationAudioDecodeFailure {
            message: "the abort signal fired before the decode completed",
            reason: MediaFoundationAudioDecodeExplanationReason::Aborted,
        });
    }
    return Ok(());
}

/// Decodes AAC (ADTS) or MP4/M4A audio bytes through Media Foundation, routing by the MIME
/// essence `flight-audio`'s decode slots use. Returns `None` for an unknown type, a missing AAC
/// decoder, unreadable input, an exceeded limit, an aborted signal or a disposed host;
/// `explain_media_foundation_audio_host_decode` distinguishes the reason.
pub fn decode_audio_with_media_foundation_audio_host(
    host: &MediaFoundationAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> Option<Ref<AudioBuffer>> {
    let format = resolve_media_foundation_audio_format(mime_type);
    return decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal).ok();
}

fn decode_platform(
    api: &MediaFoundationApi,
    options: &MediaFoundationAudioHostOptions,
    bytes: &[u8],
    format: MediaFoundationAudioFormat,
    watch: &MediaFoundationAudioWatch<'_>,
) -> Result<Ref<AudioBuffer>, MediaFoundationAudioDecodeFailure> {
    #[cfg(windows)]
    {
        return crate::windows_audio::decode_windows_media_foundation_audio(
            &api.entries,
            options,
            bytes,
            format,
            watch,
        );
    }
    #[cfg(not(windows))]
    {
        let _ = (options, bytes, format, watch);
        match api.unconstructible {}
    }
}

fn decode_with_parts(
    api: &MediaFoundationApi,
    state: &MediaFoundationAudioHostState,
    options: &MediaFoundationAudioHostOptions,
    bytes: &[u8],
    format: Option<MediaFoundationAudioFormat>,
    signal: Option<&AbortSignal>,
) -> Result<Ref<AudioBuffer>, MediaFoundationAudioDecodeFailure> {
    let watch = MediaFoundationAudioWatch { signal, state };
    check_media_foundation_audio_watch(&watch)?;
    let fail = |reason, message| {
        return Err(MediaFoundationAudioDecodeFailure { message, reason });
    };
    let Some(format) = format else {
        return fail(
            MediaFoundationAudioDecodeExplanationReason::UnsupportedMimeType,
            "the audio MIME type names no container this host decodes",
        );
    };
    if bytes.is_empty() {
        return fail(
            MediaFoundationAudioDecodeExplanationReason::EmptyInput,
            "encoded audio input is empty",
        );
    }
    if bytes.len() > options.max_encoded_bytes || u32::try_from(bytes.len()).is_err() {
        return fail(
            MediaFoundationAudioDecodeExplanationReason::InputTooLarge,
            "encoded audio input exceeds the host limit",
        );
    }
    // A panic inside the platform binding fails the decode closed instead of unwinding through
    // the caller's executor.
    let decoded = catch_unwind(AssertUnwindSafe(|| {
        return decode_platform(api, options, bytes, format, &watch);
    }));
    return decoded.unwrap_or_else(|_| {
        return fail(
            MediaFoundationAudioDecodeExplanationReason::DecodeFailed,
            "the Media Foundation decode panicked",
        );
    });
}

/// Appends interleaved 32-bit float frames to one Vec per channel and returns the frames added.
/// A trailing partial frame is ignored. `channels` must hold at least one Vec.
pub fn deinterleave_media_foundation_float_samples(
    channels: &mut [Vec<f32>],
    interleaved: &[u8],
) -> usize {
    let count = channels.len();
    if count == 0 {
        return 0;
    }
    let frame_bytes = count * 4;
    let frames = interleaved.len() / frame_bytes;
    for frame in interleaved.chunks_exact(frame_bytes) {
        for (channel, sample) in channels.iter_mut().zip(frame.as_chunks::<4>().0) {
            channel.push(f32::from_le_bytes(*sample));
        }
    }
    return frames;
}

/// Makes the host and every retained capability callback fail closed: later decodes resolve to
/// `None`, a decode in progress stops at its next sample, and `can_play_type` answers `false`.
/// Media Foundation itself stays started for the process. Disposing twice is a no-op, and dropping
/// the host disposes it.
pub fn dispose_media_foundation_audio_host(host: &mut MediaFoundationAudioHost) {
    host.state.alive.store(false, Ordering::Release);
}

/// Re-runs the bounded decode and reports why the matching direct or capability call returns
/// `None`, or `Ready` when it succeeds. Nothing is retained.
pub fn explain_media_foundation_audio_host_decode(
    host: &MediaFoundationAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> MediaFoundationAudioDecodeExplanation {
    let format = resolve_media_foundation_audio_format(mime_type);
    return match decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal) {
        Ok(_) => MediaFoundationAudioDecodeExplanation {
            message: String::new(),
            reason: MediaFoundationAudioDecodeExplanationReason::Ready,
        },
        Err(failure) => MediaFoundationAudioDecodeExplanation {
            message: failure.message.to_string(),
            reason: failure.reason,
        },
    };
}

/// Reports why `create_media_foundation_audio_host` rejects `options`, or `Valid` when it accepts
/// them.
pub fn explain_media_foundation_audio_host_options(
    options: &MediaFoundationAudioHostOptions,
) -> MediaFoundationAudioHostOptionsExplanation {
    return match validate_options(options) {
        Ok(()) => MediaFoundationAudioHostOptionsExplanation {
            message: String::new(),
            reason: MediaFoundationAudioHostOptionsExplanationReason::Valid,
        },
        Err((reason, message)) => MediaFoundationAudioHostOptionsExplanation {
            message: message.to_string(),
            reason,
        },
    };
}

/// Borrowed playability query: `true` for an AAC or MP4 audio MIME type whose `codecs`, if given,
/// are all AAC (`mp4a.40.*`), while the host is live and Media Foundation has an AAC decoder.
pub fn get_media_foundation_audio_host_codec_capability(
    host: &MediaFoundationAudioHost,
) -> &HostAudioCodecCapability {
    return &host.codec;
}

/// Borrowed decode capabilities: the `aac` and `mp4` slots when an AAC decoder is registered,
/// every slot empty otherwise. Retained callbacks fail closed after the host is disposed.
pub fn get_media_foundation_audio_host_decode_capabilities(
    host: &MediaFoundationAudioHost,
) -> &HostAudioDecodeCapabilities {
    return &host.decode;
}

/// The provider identity every capability this host fills carries.
pub fn get_media_foundation_audio_host_provider(host: &MediaFoundationAudioHost) -> &ProviderRef {
    return &host.provider;
}

/// Whether the host has been disposed, explicitly or by drop of the owner.
pub fn is_media_foundation_audio_host_disposed(host: &MediaFoundationAudioHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

/// The container a MIME type routes to, by the essence aliases `flight-audio`'s decode slots use,
/// or `None` for a type this host does not decode.
pub fn resolve_media_foundation_audio_format(
    mime_type: &str,
) -> Option<MediaFoundationAudioFormat> {
    return match get_audio_mime_type_essence(mime_type).as_str() {
        "audio/aac" | "audio/aacp" => Some(MediaFoundationAudioFormat::Aac),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => Some(MediaFoundationAudioFormat::Mp4),
        _ => None,
    };
}

fn validate_options(
    options: &MediaFoundationAudioHostOptions,
) -> Result<
    (),
    (
        MediaFoundationAudioHostOptionsExplanationReason,
        &'static str,
    ),
> {
    if !(1..=MAX_AUDIO_BUFFER_CHANNELS).contains(&options.max_channels) {
        return Err((
            MediaFoundationAudioHostOptionsExplanationReason::MaxChannelsOutOfRange,
            "max_channels must be from 1 to 32",
        ));
    }
    if options.max_decoded_samples == 0 {
        return Err((
            MediaFoundationAudioHostOptionsExplanationReason::MaxDecodedSamplesZero,
            "max_decoded_samples must be greater than zero",
        ));
    }
    if options.max_encoded_bytes == 0 {
        return Err((
            MediaFoundationAudioHostOptionsExplanationReason::MaxEncodedBytesZero,
            "max_encoded_bytes must be greater than zero",
        ));
    }
    return Ok(());
}

impl Drop for MediaFoundationAudioHost {
    fn drop(&mut self) {
        return dispose_media_foundation_audio_host(self);
    }
}

pub(crate) const MAX_AUDIO_BUFFER_CHANNELS: usize = 32;
