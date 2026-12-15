// This file is included in the feature's generated host section.
// The registry of live AudioToolbox audio hosts and of the decode capability group and codec
// capability each one lends to C, plus the AudioToolbox availability queries. The Media
// Foundation function table never crosses C: each creator and query loads it, which is idempotent.
// A host handle and a lent handle are registry tokens (registry_tokens.rs), never dereferenced: a
// consumer such as flight_load_audio_resource_from_bytes resolves a lent handle to a clone, whose
// closures share the host's decoder state for the length of the call. Disposing a host removes its
// handles first, so a handle used afterwards, or one forged, stale or of another family, resolves
// to nothing and the consumer returns its failure value; a closure a call already holds fails
// closed because the host is marked disposed. Calls may come from any thread: one registry lock
// serializes them.
pub struct FfiAudioToolboxAudioHostHandle {
    _token_only: [u8; 0],
}

struct FfiAudioToolboxAudioHostEntry {
    host: flight_host_audiotoolbox_codecs::AudioToolboxAudioHost,
    decode: usize,
    codec: usize,
}

struct FfiAudioToolboxAudioHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiAudioToolboxAudioHostEntry>,
    decode: std::collections::BTreeMap<usize, flight_sdk::HostAudioDecodeCapabilities>,
    codec: std::collections::BTreeMap<usize, flight_sdk::HostAudioCodecCapability>,
}

static FFI_AUDIOTOOLBOX_AUDIO_HOSTS: std::sync::Mutex<FfiAudioToolboxAudioHostRegistry> =
    std::sync::Mutex::new(FfiAudioToolboxAudioHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        decode: std::collections::BTreeMap::new(),
        codec: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_audiotoolbox_audio_hosts() -> std::sync::MutexGuard<'static, FfiAudioToolboxAudioHostRegistry> {
    return FFI_AUDIOTOOLBOX_AUDIO_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

// Runs `body` with the live host `host` names, under the registry lock and inside a panic boundary;
// `None` for NULL, a handle of another family, a handle no live host holds, or a contained panic.
fn ffi_with_audiotoolbox_audio_host<R>(
    host: *mut FfiAudioToolboxAudioHostHandle,
    body: impl FnOnce(&FfiAudioToolboxAudioHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_AUDIOTOOLBOX_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_audiotoolbox_audio_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_audiotoolbox_lent_codec(
    handle: *const flight_sdk::HostAudioCodecCapability,
) -> Option<flight_sdk::HostAudioCodecCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_AUDIOTOOLBOX_CODEC_TOKEN_TAG) {
        return None;
    }
    return ffi_audiotoolbox_audio_hosts().codec.get(&token).cloned();
}

fn ffi_resolve_audiotoolbox_lent_decode(
    handle: *const flight_sdk::HostAudioDecodeCapabilities,
) -> Option<flight_sdk::HostAudioDecodeCapabilities> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_AUDIOTOOLBOX_DECODE_TOKEN_TAG) {
        return None;
    }
    return ffi_audiotoolbox_audio_hosts().decode.get(&token).cloned();
}

fn ffi_audiotoolbox_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Loads Apple's AudioToolbox at run time and creates an AAC decode host over it (options NULL takes flight_create_audiotoolbox_audio_host_options defaults); returns an owned opaque host, released with flight_dispose_audiotoolbox_audio_host. Its aac (ADTS) and mp4 (MP4/M4A) decode slots are always filled: AudioToolbox carries an AAC decoder on every macOS and iOS release. options is borrowed for this call only. Returns NULL when AudioToolbox cannot be loaded (flight_explain_audiotoolbox_api says why; always off macOS and iOS), when options are out of range (flight_explain_audiotoolbox_audio_host_options says which), when the handle sequence is exhausted, or when the host panics. The handle is a registry token, never a pointer to memory: a disposed, unknown, forged or other-family handle makes every host call fail closed. AudioToolbox audio host calls may come from any thread: one registry lock serializes them."]
#[doc = "flight-ffi ownership|owned-return|flight_dispose_audiotoolbox_audio_host|FfiAudioToolboxAudioHostHandle"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_audiotoolbox_audio_host(
    options: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) -> *mut FfiAudioToolboxAudioHostHandle {
    let options = unsafe { options.as_ref() }.cloned();
    let Ok(Some(mut host)) = std::panic::catch_unwind(|| {
        let api = flight_host_audiotoolbox_codecs::load_audiotoolbox_api()?;
        flight_host_audiotoolbox_codecs::create_audiotoolbox_audio_host(
            &api,
            options.as_ref(),
        )
    }) else {
        return std::ptr::null_mut();
    };
    let decode = flight_host_audiotoolbox_codecs::get_audiotoolbox_audio_host_decode_capabilities(&host).clone();
    let codec = flight_host_audiotoolbox_codecs::get_audiotoolbox_audio_host_codec_capability(&host).clone();
    let (Some(token), Some(decode_token), Some(codec_token)) = (
        ffi_mint_registry_token(FFI_AUDIOTOOLBOX_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_AUDIOTOOLBOX_DECODE_TOKEN_TAG),
        ffi_mint_registry_token(FFI_AUDIOTOOLBOX_CODEC_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_audiotoolbox_codecs::dispose_audiotoolbox_audio_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_audiotoolbox_audio_hosts();
    registry.decode.insert(decode_token, decode);
    registry.codec.insert(codec_token, codec);
    registry.hosts.insert(
        token,
        FfiAudioToolboxAudioHostEntry {
            host,
            decode: decode_token,
            codec: codec_token,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns owned default AudioToolbox audio host options: 32 channels, 64 Mi decoded samples and 256 MiB of encoded input. Set fields with the flight_set_audiotoolbox_audio_host_options_* accessors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audiotoolbox_audio_host_options|flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_audiotoolbox_audio_host_options()
-> *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions {
    return Box::into_raw(Box::new(
        flight_host_audiotoolbox_codecs::create_audiotoolbox_audio_host_options(),
    ));
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Disposes the host now and releases its handle. Its lent handles stop resolving first, so a decode group or codec capability used afterwards makes its consumer return its failure value; a closure a call already holds fails closed, and a decode in progress stops at its next sample. The framework stays loaded for the process. NULL, a disposed, unknown or foreign handle is a no-op, so disposing twice is safe. A Rust panic inside the host is contained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_dispose_audiotoolbox_audio_host(host: *mut FfiAudioToolboxAudioHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_AUDIOTOOLBOX_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_audiotoolbox_audio_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.decode.remove(&entry.decode);
        registry.codec.remove(&entry.codec);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_audiotoolbox_codecs::dispose_audiotoolbox_audio_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns why AudioToolbox cannot be loaded, or 0 when it loads: 0 Ready, 1 FrameworkMissing (every platform but macOS and iOS), 2 EntryPointMissing; 4294967295 for a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_audiotoolbox_api() -> u32 {
    return std::panic::catch_unwind(flight_host_audiotoolbox_codecs::explain_audiotoolbox_api)
        .map_or(u32::MAX, |reason| reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Re-runs the bounded decode of len bytes as mime_type (UTF-8), without an abort signal, and returns an owned explanation: Ready when the decode produces a buffer, or why the decode group's slot would fail. Nothing is retained. Returns NULL for a disposed, unknown or foreign host, NULL bytes with a nonzero len, NULL or invalid UTF-8 mime_type, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audiotoolbox_audio_host_decode_explanation|flight_host_audiotoolbox_codecs::AudioToolboxAudioDecodeExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_audiotoolbox_audio_host_decode(
    host: *mut FfiAudioToolboxAudioHostHandle,
    bytes: *const u8,
    len: usize,
    mime_type: *const std::ffi::c_char,
) -> *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioDecodeExplanation {
    if bytes.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let Some(mime_type) = (unsafe { ffi_c_str(mime_type) }) else {
        return std::ptr::null_mut();
    };
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, len) };
    return ffi_with_audiotoolbox_audio_host(host, |entry| {
        flight_host_audiotoolbox_codecs::explain_audiotoolbox_audio_host_decode(
            &entry.host,
            bytes,
            mime_type,
            None,
        )
    })
    .map_or(std::ptr::null_mut(), |explanation| {
        Box::into_raw(Box::new(explanation))
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Explains whether flight_create_audiotoolbox_audio_host accepts options and returns an owned explanation: Valid, or which limit is out of range. options is borrowed for this call only. Returns NULL for NULL or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audiotoolbox_audio_host_options_explanation|flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptionsExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_audiotoolbox_audio_host_options(
    options: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) -> *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptionsExplanation {
    let Some(options) = (unsafe { options.as_ref() }) else {
        return std::ptr::null_mut();
    };
    return std::panic::catch_unwind(|| {
        flight_host_audiotoolbox_codecs::explain_audiotoolbox_audio_host_options(options)
    })
    .map_or(std::ptr::null_mut(), |explanation| {
        Box::into_raw(Box::new(explanation))
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Releases an owned AudioToolbox audio host decode explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audiotoolbox_audio_host_decode_explanation(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioDecodeExplanation,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Releases owned AudioToolbox audio host options. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audiotoolbox_audio_host_options(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Releases an owned AudioToolbox audio host options explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audiotoolbox_audio_host_options_explanation(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptionsExplanation,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Lends the host's codec capability: the HostAudioCodecCapability flight_can_play_audio_type and flight_select_audio_resource_url take. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the capability the live host still holds, and after flight_dispose_audiotoolbox_audio_host, or for a forged, stale or other-family handle, they return their failure value. Returns NULL for a disposed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not disposed; flight_dispose_audiotoolbox_audio_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_codec_capability(
    host: *mut FfiAudioToolboxAudioHostHandle,
) -> *const flight_sdk::HostAudioCodecCapability {
    return ffi_with_audiotoolbox_audio_host(host, |entry| entry.codec)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Lends the host's decode capability group: the HostAudioDecodeCapabilities flight_load_audio_resource_from_bytes and every other audio decode consumer take, with its aac and mp4 slots filled and every other slot empty. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the group the live host still holds, and after flight_dispose_audiotoolbox_audio_host, or for a forged, stale or other-family handle, they return their failure value without decoding. Returns NULL for a disposed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not disposed; flight_dispose_audiotoolbox_audio_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_decode_capabilities(
    host: *mut FfiAudioToolboxAudioHostHandle,
) -> *const flight_sdk::HostAudioDecodeCapabilities {
    return ffi_with_audiotoolbox_audio_host(host, |entry| entry.decode)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns an owned copy of the decode explanation message (empty for Ready), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_decode_explanation_message(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioDecodeExplanation,
) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| {
        ffi_audiotoolbox_owned_c_string(&explanation.message)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns why the explained decode would fail: 0 Ready, 1 Disposed, 2 Aborted, 3 UnsupportedMimeType, 4 DecoderMissing, 5 EmptyInput, 6 InputTooLarge, 7 MalformedInput, 8 NoAudioStream, 9 UnsupportedChannelCount, 10 UnsupportedSampleRate, 11 NoAudioFrames, 12 ResourceLimitExceeded, 13 DecodeFailed; 4294967295 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_decode_explanation_reason(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioDecodeExplanation,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(u32::MAX, |explanation| explanation.reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns an owned copy of the options explanation message (empty for Valid), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_options_explanation_message(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptionsExplanation,
) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| {
        ffi_audiotoolbox_owned_c_string(&explanation.message)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns why the explained options are rejected: 0 Valid, 1 MaxChannelsOutOfRange, 2 MaxDecodedSamplesZero, 3 MaxEncodedBytesZero; 4294967295 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_options_explanation_reason(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptionsExplanation,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(u32::MAX, |explanation| explanation.reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns the most channels a decoded buffer may carry, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_options_max_channels(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_channels);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns the most decoded samples (frames times channels) one decode may produce, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_options_max_decoded_samples(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_decoded_samples);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns the most encoded bytes one decode accepts, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_audiotoolbox_audio_host_options_max_encoded_bytes(
    ptr: *const flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_encoded_bytes);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live host: true after flight_dispose_audiotoolbox_audio_host, and for NULL, unknown or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_audiotoolbox_audio_host_disposed(
    host: *mut FfiAudioToolboxAudioHostHandle,
) -> bool {
    return ffi_with_audiotoolbox_audio_host(host, |entry| {
        flight_host_audiotoolbox_codecs::is_audiotoolbox_audio_host_disposed(&entry.host)
    })
    .unwrap_or(true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Sets the most channels a decoded buffer may carry (1 to 32 is accepted at creation) and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_audiotoolbox_audio_host_options_max_channels(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_channels = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Sets the most decoded samples one decode may produce and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_audiotoolbox_audio_host_options_max_decoded_samples(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_decoded_samples = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_AUDIOTOOLBOX"]
#[doc = "flight-ffi contract|Sets the most encoded bytes one decode accepts and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_audiotoolbox_audio_host_options_max_encoded_bytes(
    ptr: *mut flight_host_audiotoolbox_codecs::AudioToolboxAudioHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_encoded_bytes = value;
    return value;
}
