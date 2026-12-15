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

use crate::gstreamer_api::GstreamerApi;
use crate::types::*;

pub(crate) struct GstreamerAudioDecodeFailure {
    pub(crate) message: &'static str,
    pub(crate) reason: GstreamerAudioDecodeExplanationReason,
}

/// What a decode re-reads between samples, so dispose and abort end it promptly.
pub(crate) struct GstreamerAudioWatch<'a> {
    pub(crate) signal: Option<&'a AbortSignal>,
    pub(crate) state: &'a GstreamerAudioHostState,
}

fn create_decode_slot(
    api: &GstreamerApi,
    state: &Arc<GstreamerAudioHostState>,
    options: &GstreamerAudioHostOptions,
    provider: &ProviderRef,
    format: GstreamerAudioFormat,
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

/// Creates an AAC decode host over a loaded GStreamer, or `None` when `options` are out of
/// range (`explain_gstreamer_audio_host_options` says which). The `aac` and `mp4` slots are
/// filled independently when the installed plugins support each container.
pub fn create_gstreamer_audio_host(
    api: &GstreamerApi,
    options: Option<&GstreamerAudioHostOptions>,
) -> Option<GstreamerAudioHost> {
    let options = options
        .cloned()
        .unwrap_or_else(create_gstreamer_audio_host_options);
    if validate_options(&options).is_err() {
        return None;
    }
    let provider: ProviderRef = Arc::new(GstreamerAudioHostProvider);
    let state = Arc::new(GstreamerAudioHostState {
        alive: AtomicBool::new(true),
    });
    let available = [GstreamerAudioFormat::Aac, GstreamerAudioFormat::Mp4]
        .map(|format| crate::gstreamer_audio_decoder::select_aac_decoder(api, format).is_ok());
    let codec = {
        let state = state.clone();
        HostAudioCodecCapability {
            can_play_type: Arc::new(move |mime_type| {
                return state.alive.load(Ordering::Acquire)
                    && resolve_gstreamer_audio_format(mime_type)
                        .is_some_and(|format| available[format as usize]);
            }),
            provider: provider.clone(),
        }
    };
    let slot = |format| {
        return available[format as usize]
            .then(|| create_decode_slot(api, &state, &options, &provider, format));
    };
    let decode = HostAudioDecodeCapabilities {
        aac: slot(GstreamerAudioFormat::Aac),
        flac: None,
        mp3: None,
        mp4: slot(GstreamerAudioFormat::Mp4),
        ogg: None,
        wav: None,
        webm: None,
    };
    return Some(GstreamerAudioHost {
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
pub fn create_gstreamer_audio_host_options() -> GstreamerAudioHostOptions {
    return GstreamerAudioHostOptions {
        max_channels: 32,
        max_decoded_samples: 64 * 1024 * 1024,
        max_encoded_bytes: 256 * 1024 * 1024,
    };
}

pub(crate) fn check_gstreamer_audio_watch(
    watch: &GstreamerAudioWatch<'_>,
) -> Result<(), GstreamerAudioDecodeFailure> {
    if !watch.state.alive.load(Ordering::Acquire) {
        return Err(GstreamerAudioDecodeFailure {
            message: "the GStreamer audio host has been disposed",
            reason: GstreamerAudioDecodeExplanationReason::Disposed,
        });
    }
    if watch.signal.is_some_and(is_abort_signal_aborted) {
        return Err(GstreamerAudioDecodeFailure {
            message: "the abort signal fired before the decode completed",
            reason: GstreamerAudioDecodeExplanationReason::Aborted,
        });
    }
    return Ok(());
}

/// Decodes AAC (ADTS) or MP4/M4A audio bytes through GStreamer, routing by the MIME
/// essence `flight-audio`'s decode slots use. Returns `None` for an unknown type, unreadable input, an exceeded limit, an aborted signal or a disposed host;
/// `explain_gstreamer_audio_host_decode` distinguishes the reason.
pub fn decode_audio_with_gstreamer_audio_host(
    host: &GstreamerAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> Option<Ref<AudioBuffer>> {
    let format = resolve_gstreamer_audio_format(mime_type);
    return decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal).ok();
}

fn decode_with_parts(
    api: &GstreamerApi,
    state: &GstreamerAudioHostState,
    options: &GstreamerAudioHostOptions,
    bytes: &[u8],
    format: Option<GstreamerAudioFormat>,
    signal: Option<&AbortSignal>,
) -> Result<Ref<AudioBuffer>, GstreamerAudioDecodeFailure> {
    let watch = GstreamerAudioWatch { signal, state };
    check_gstreamer_audio_watch(&watch)?;
    let fail = |reason, message| {
        return Err(GstreamerAudioDecodeFailure { message, reason });
    };
    let Some(format) = format else {
        return fail(
            GstreamerAudioDecodeExplanationReason::UnsupportedMimeType,
            "the audio MIME type names no container this host decodes",
        );
    };
    if bytes.is_empty() {
        return fail(
            GstreamerAudioDecodeExplanationReason::EmptyInput,
            "encoded audio input is empty",
        );
    }
    if bytes.len() > options.max_encoded_bytes || u32::try_from(bytes.len()).is_err() {
        return fail(
            GstreamerAudioDecodeExplanationReason::InputTooLarge,
            "encoded audio input exceeds the host limit",
        );
    }
    // A panic inside the platform binding fails the decode closed instead of unwinding through
    // the caller's executor.
    let decoded = catch_unwind(AssertUnwindSafe(|| {
        return crate::gstreamer_audio_decoder::decode_gstreamer_audio(
            api, options, bytes, format, &watch,
        );
    }));
    return decoded.unwrap_or_else(|_| {
        return fail(
            GstreamerAudioDecodeExplanationReason::DecodeFailed,
            "the GStreamer decode panicked",
        );
    });
}

/// Makes the host and every retained capability callback fail closed: later decodes resolve to
/// `None`, a decode in progress stops at its next sample, and `can_play_type` answers `false`.
/// The GStreamer runtime itself stays loaded for the process. Disposing twice is a no-op, and dropping
/// the host disposes it.
pub fn dispose_gstreamer_audio_host(host: &mut GstreamerAudioHost) {
    host.state.alive.store(false, Ordering::Release);
}

/// Re-runs the bounded decode and reports why the matching direct or capability call returns
/// `None`, or `Ready` when it succeeds. Nothing is retained.
pub fn explain_gstreamer_audio_host_decode(
    host: &GstreamerAudioHost,
    bytes: &[u8],
    mime_type: &str,
    signal: Option<&AbortSignal>,
) -> GstreamerAudioDecodeExplanation {
    let format = resolve_gstreamer_audio_format(mime_type);
    return match decode_with_parts(&host.api, &host.state, &host.options, bytes, format, signal) {
        Ok(_) => GstreamerAudioDecodeExplanation {
            message: String::new(),
            reason: GstreamerAudioDecodeExplanationReason::Ready,
        },
        Err(failure) => GstreamerAudioDecodeExplanation {
            message: failure.message.to_string(),
            reason: failure.reason,
        },
    };
}

/// Reports why `create_gstreamer_audio_host` rejects `options`, or `Valid` when it accepts
/// them.
pub fn explain_gstreamer_audio_host_options(
    options: &GstreamerAudioHostOptions,
) -> GstreamerAudioHostOptionsExplanation {
    return match validate_options(options) {
        Ok(()) => GstreamerAudioHostOptionsExplanation {
            message: String::new(),
            reason: GstreamerAudioHostOptionsExplanationReason::Valid,
        },
        Err((reason, message)) => GstreamerAudioHostOptionsExplanation {
            message: message.to_string(),
            reason,
        },
    };
}

/// Borrowed playability query: `true` for an AAC or MP4 audio MIME type whose `codecs`, if given,
/// are all AAC (`mp4a.40.*`), while the host is live and the container has a decode slot.
pub fn get_gstreamer_audio_host_codec_capability(
    host: &GstreamerAudioHost,
) -> &HostAudioCodecCapability {
    return &host.codec;
}

/// Borrowed decode capabilities: the `aac` and `mp4` slots reflect installed plugins.
/// Retained callbacks fail closed after the host is disposed.
pub fn get_gstreamer_audio_host_decode_capabilities(
    host: &GstreamerAudioHost,
) -> &HostAudioDecodeCapabilities {
    return &host.decode;
}

/// The provider identity every capability this host fills carries.
pub fn get_gstreamer_audio_host_provider(host: &GstreamerAudioHost) -> &ProviderRef {
    return &host.provider;
}

/// Whether the host has been disposed, explicitly or by drop of the owner.
pub fn is_gstreamer_audio_host_disposed(host: &GstreamerAudioHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

/// The container a MIME type routes to, by the essence aliases `flight-audio`'s decode slots use,
/// or `None` for a type this host does not decode.
pub fn resolve_gstreamer_audio_format(mime_type: &str) -> Option<GstreamerAudioFormat> {
    if let Some(codecs) = get_audio_mime_type_parameter(mime_type, "codecs")
        && !codecs.split(',').all(|codec| {
            let codec = codec.trim().to_ascii_lowercase();
            return codec == "mp4a" || codec.starts_with("mp4a.40.");
        })
    {
        return None;
    }
    return match get_audio_mime_type_essence(mime_type).as_str() {
        "audio/aac" | "audio/aacp" => Some(GstreamerAudioFormat::Aac),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => Some(GstreamerAudioFormat::Mp4),
        _ => None,
    };
}

fn validate_options(
    options: &GstreamerAudioHostOptions,
) -> Result<(), (GstreamerAudioHostOptionsExplanationReason, &'static str)> {
    if !(1..=MAX_AUDIO_BUFFER_CHANNELS).contains(&options.max_channels) {
        return Err((
            GstreamerAudioHostOptionsExplanationReason::MaxChannelsOutOfRange,
            "max_channels must be from 1 to 32",
        ));
    }
    if options.max_decoded_samples == 0 {
        return Err((
            GstreamerAudioHostOptionsExplanationReason::MaxDecodedSamplesZero,
            "max_decoded_samples must be greater than zero",
        ));
    }
    if options.max_encoded_bytes == 0 {
        return Err((
            GstreamerAudioHostOptionsExplanationReason::MaxEncodedBytesZero,
            "max_encoded_bytes must be greater than zero",
        ));
    }
    return Ok(());
}

impl Drop for GstreamerAudioHost {
    fn drop(&mut self) {
        return dispose_gstreamer_audio_host(self);
    }
}

pub(crate) const MAX_AUDIO_BUFFER_CHANNELS: usize = 32;
