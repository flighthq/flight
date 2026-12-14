// This file is included in the feature's generated host section.
// The registry of live OpenAL Soft engines and of the device, mixer and stream capabilities each one
// lends to C. A host handle and a lent handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer such as flight_create_audio_device_handle resolves a lent handle to a
// clone whose closures share the engine's state. Destroying a host removes its handles first, so a
// handle used afterwards, or one forged, stale or of another family, resolves to nothing and the
// consumer returns its failure value; a closure a call already holds fails closed because the engine
// is marked destroyed. The pump runs outside the registry lock, so ended and needs-samples listeners
// may call back into any host function. OpenAL host calls may come from any thread.
pub struct FfiOpenAlAudioHostHandle {
    _token_only: [u8; 0],
}

struct FfiOpenAlAudioHostEntry {
    host: std::sync::Arc<flight_media_openal::OpenAlAudioHost>,
    device: usize,
    mixer: usize,
    stream: usize,
}

struct FfiOpenAlAudioHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiOpenAlAudioHostEntry>,
    device: std::collections::BTreeMap<usize, flight_sdk::HostAudioDeviceCapability>,
    mixer: std::collections::BTreeMap<usize, flight_sdk::HostAudioMixerCapability>,
    stream: std::collections::BTreeMap<usize, flight_sdk::HostAudioStreamCapability>,
}

static FFI_OPENAL_AUDIO_HOSTS: std::sync::Mutex<FfiOpenAlAudioHostRegistry> =
    std::sync::Mutex::new(FfiOpenAlAudioHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        device: std::collections::BTreeMap::new(),
        mixer: std::collections::BTreeMap::new(),
        stream: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_openal_audio_hosts() -> std::sync::MutexGuard<'static, FfiOpenAlAudioHostRegistry> {
    return FFI_OPENAL_AUDIO_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

// The live engine `host` names, cloned out of the registry so the caller runs without its lock;
// `None` for NULL, a handle of another family, or a handle no live host holds.
fn ffi_openal_audio_host(
    host: *mut FfiOpenAlAudioHostHandle,
) -> Option<std::sync::Arc<flight_media_openal::OpenAlAudioHost>> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_HOST_TOKEN_TAG) {
        return None;
    }
    return ffi_openal_audio_hosts()
        .hosts
        .get(&token)
        .map(|entry| entry.host.clone());
}

// The lent token of one capability kind for a live host, or `None`.
fn ffi_openal_audio_host_lent(
    host: *mut FfiOpenAlAudioHostHandle,
    pick: impl FnOnce(&FfiOpenAlAudioHostEntry) -> usize,
) -> Option<usize> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_HOST_TOKEN_TAG) {
        return None;
    }
    return ffi_openal_audio_hosts().hosts.get(&token).map(pick);
}

fn ffi_resolve_openal_audio_device(
    handle: *const flight_sdk::HostAudioDeviceCapability,
) -> Option<flight_sdk::HostAudioDeviceCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_DEVICE_TOKEN_TAG) {
        return None;
    }
    return ffi_openal_audio_hosts().device.get(&token).cloned();
}

fn ffi_resolve_openal_audio_mixer(
    handle: *const flight_sdk::HostAudioMixerCapability,
) -> Option<flight_sdk::HostAudioMixerCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_MIXER_TOKEN_TAG) {
        return None;
    }
    return ffi_openal_audio_hosts().mixer.get(&token).cloned();
}

fn ffi_resolve_openal_audio_stream(
    handle: *const flight_sdk::HostAudioStreamCapability,
) -> Option<flight_sdk::HostAudioStreamCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_STREAM_TOKEN_TAG) {
        return None;
    }
    return ffi_openal_audio_hosts().stream.get(&token).cloned();
}

// A borrowed environment reverb handle, as flight_create_openal_environment_reverb_effect boxes it.
unsafe fn ffi_openal_environment_reverb<'a>(
    effect: *const std::ffi::c_void,
) -> Option<&'a flight_sdk::Ref<flight_media_openal::OpenAlEnvironmentReverbEffect>> {
    return unsafe {
        (effect as *const flight_sdk::Ref<flight_media_openal::OpenAlEnvironmentReverbEffect>)
            .as_ref()
    };
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Creates an OpenAL Soft engine over api (borrowed for this call; its entry points are copied) that opens its devices on output_device (UTF-8, as flight_get_openal_output_device_name lists it), or on the default output when output_device is NULL, and returns an owned opaque host; release it with flight_destroy_openal_audio_host. No device opens until the lent device capability creates one, so this succeeds on a machine without audio. Returns NULL for NULL api, invalid UTF-8 output_device, an exhausted handle sequence, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_openal_audio_host|FfiOpenAlAudioHostHandle"]
#[doc = "flight-ffi nullable|output_device"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_openal_audio_host(
    api: *const flight_media_openal::OpenAlApi,
    output_device: *const std::ffi::c_char,
) -> *mut FfiOpenAlAudioHostHandle {
    let Some(api) = (unsafe { api.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let output_device = if output_device.is_null() {
        None
    } else {
        match unsafe { ffi_c_str(output_device) } {
            Some(name) => Some(name.to_string()),
            None => return std::ptr::null_mut(),
        }
    };
    let Ok(host) = std::panic::catch_unwind(|| {
        flight_media_openal::create_openal_audio_host(api, output_device.as_deref())
    }) else {
        return std::ptr::null_mut();
    };
    let capabilities = flight_media_openal::get_openal_audio_host_capabilities(&host);
    let (Some(device), Some(mixer), Some(stream)) = (
        capabilities.device.clone(),
        capabilities.mixer.clone(),
        capabilities.stream.clone(),
    ) else {
        return std::ptr::null_mut();
    };
    let (Some(token), Some(device_token), Some(mixer_token), Some(stream_token)) = (
        ffi_mint_registry_token(FFI_OPENAL_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_OPENAL_DEVICE_TOKEN_TAG),
        ffi_mint_registry_token(FFI_OPENAL_MIXER_TOKEN_TAG),
        ffi_mint_registry_token(FFI_OPENAL_STREAM_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_media_openal::destroy_openal_audio_host(&host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_openal_audio_hosts();
    registry.device.insert(device_token, device);
    registry.mixer.insert(mixer_token, mixer);
    registry.stream.insert(stream_token, stream);
    registry.hosts.insert(
        token,
        FfiOpenAlAudioHostEntry {
            host: std::sync::Arc::new(host),
            device: device_token,
            mixer: mixer_token,
            stream: stream_token,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns a new OpenAL Soft environment reverb descriptor with the generic room's values; release it with flight_free_openal_environment_reverb_effect_ref and pass it to a bus through flight_upcast_openal_environment_reverb_effect. Only the OpenAL engine applies it; another engine reports the kind unsupported."]
#[doc = "flight-ffi ownership|owned-return|flight_free_openal_environment_reverb_effect_ref|flight_sdk::Ref<flight_media_openal::OpenAlEnvironmentReverbEffect>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_openal_environment_reverb_effect() -> *mut std::ffi::c_void {
    let effect = flight_media_openal::create_openal_environment_reverb_effect();
    return Box::into_raw(Box::new(effect)) as *mut std::ffi::c_void;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Destroys the engine now: every source, buffer, effect and OpenAL device it opened is released, and its handle and lent capabilities stop resolving first, so a consumer given one afterwards returns its failure value and a closure a call already holds fails closed. NULL, a destroyed, unknown or foreign handle is a no-op, so destroying twice is safe. A Rust panic inside the engine is contained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_openal_audio_host(host: *mut FfiOpenAlAudioHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_OPENAL_HOST_TOKEN_TAG) {
        return;
    }
    let entry = {
        let mut registry = ffi_openal_audio_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.device.remove(&entry.device);
        registry.mixer.remove(&entry.mixer);
        registry.stream.remove(&entry.stream);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_media_openal::destroy_openal_audio_host(&entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Says why OpenAL Soft would not load from library (a path or file name, UTF-8), or from the platform's usual names when library is NULL: 0 Ready, 1 LibraryMissing, 2 EntryPointMissing; 4294967295 for invalid UTF-8 or a contained panic."]
#[doc = "flight-ffi nullable|library"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_openal_api(library: *const std::ffi::c_char) -> u32 {
    let library = if library.is_null() {
        None
    } else {
        match unsafe { ffi_c_str(library) } {
            Some(name) => Some(name.to_string()),
            None => return u32::MAX,
        }
    };
    return std::panic::catch_unwind(|| {
        flight_media_openal::explain_openal_api(library.as_deref())
    })
    .map_or(u32::MAX, |reason| match reason {
        flight_media_openal::OpenAlApiExplanationReason::Ready => 0,
        flight_media_openal::OpenAlApiExplanationReason::LibraryMissing => 1,
        flight_media_openal::OpenAlApiExplanationReason::EntryPointMissing => 2,
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Says why an engine over api would not open a device on output_device (UTF-8; NULL is the default output): 0 Ready, 1 DeviceUnavailable, 2 ContextUnavailable, 3 ExtensionMissing. It opens and closes the device to find out. api is borrowed for this call only. Returns 4294967295 for NULL api, invalid UTF-8, or a contained panic."]
#[doc = "flight-ffi nullable|output_device"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_openal_audio_device(
    api: *const flight_media_openal::OpenAlApi,
    output_device: *const std::ffi::c_char,
) -> u32 {
    let Some(api) = (unsafe { api.as_ref() }) else {
        return u32::MAX;
    };
    let output_device = if output_device.is_null() {
        None
    } else {
        match unsafe { ffi_c_str(output_device) } {
            Some(name) => Some(name.to_string()),
            None => return u32::MAX,
        }
    };
    return std::panic::catch_unwind(|| {
        flight_media_openal::explain_openal_audio_device(api, output_device.as_deref())
    })
    .map_or(u32::MAX, |reason| match reason {
        flight_media_openal::OpenAlAudioDeviceExplanationReason::Ready => 0,
        flight_media_openal::OpenAlAudioDeviceExplanationReason::DeviceUnavailable => 1,
        flight_media_openal::OpenAlAudioDeviceExplanationReason::ContextUnavailable => 2,
        flight_media_openal::OpenAlAudioDeviceExplanationReason::ExtensionMissing => 3,
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Releases owned OpenAL entry points. Engines created over them keep their own copy. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_openal_api(ptr: *mut flight_media_openal::OpenAlApi) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Releases an owned environment reverb descriptor handle. An effect handle upcast from it keeps the descriptor alive. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_openal_environment_reverb_effect_ref(
    ptr: *mut flight_sdk::Ref<flight_media_openal::OpenAlEnvironmentReverbEffect>,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Lends the engine's device capability: the HostAudioDeviceCapability flight_create_audio_device_handle, flight_play_audio_resource and every other device consumer take. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the capability the live host still holds, and after flight_destroy_openal_audio_host, or for a forged, stale or other-family handle, they return their failure value. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_openal_audio_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_audio_host_device_capability(
    host: *mut FfiOpenAlAudioHostHandle,
) -> *const flight_sdk::HostAudioDeviceCapability {
    return ffi_openal_audio_host_lent(host, |entry| entry.device)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Lends the engine's mixer capability: the HostAudioMixerCapability flight_create_audio_mixer, flight_set_audio_bus_effects and every other mixer consumer take. Every call on a live host returns the same handle, resolved as the device capability is. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_openal_audio_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_audio_host_mixer_capability(
    host: *mut FfiOpenAlAudioHostHandle,
) -> *const flight_sdk::HostAudioMixerCapability {
    return ffi_openal_audio_host_lent(host, |entry| entry.mixer)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Lends the engine's stream capability: the HostAudioStreamCapability flight_play_audio_stream and every other stream consumer take. Every call on a live host returns the same handle, resolved as the device capability is. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_openal_audio_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_audio_host_stream_capability(
    host: *mut FfiOpenAlAudioHostHandle,
) -> *const flight_sdk::HostAudioStreamCapability {
    return ffi_openal_audio_host_lent(host, |entry| entry.stream)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns how many output devices OpenAL Soft lists through api, the names flight_create_openal_audio_host accepts; 0 for NULL or a contained panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_output_device_count(
    api: *const flight_media_openal::OpenAlApi,
) -> usize {
    let Some(api) = (unsafe { api.as_ref() }) else {
        return 0;
    };
    return std::panic::catch_unwind(|| flight_media_openal::list_openal_output_devices(api).len())
        .unwrap_or(0);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns an owned copy of the output device name at index in OpenAL Soft's list, or NULL for NULL api, an index past the end, or a contained panic. The list is read again on each call, so a device added or removed between calls shifts it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_output_device_name(
    api: *const flight_media_openal::OpenAlApi,
    index: usize,
) -> *mut std::ffi::c_char {
    let Some(api) = (unsafe { api.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let Ok(Some(name)) = std::panic::catch_unwind(|| {
        flight_media_openal::list_openal_output_devices(api)
            .into_iter()
            .nth(index)
    }) else {
        return std::ptr::null_mut();
    };
    return std::ffi::CString::new(name.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Resets the environment reverb descriptor to the generic room's values. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_initialize_openal_environment_reverb_effect(
    effect: *mut std::ffi::c_void,
) {
    if let Some(effect) = unsafe { ffi_openal_environment_reverb(effect) } {
        flight_media_openal::initialize_openal_environment_reverb_effect(
            &mut effect
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Opens OpenAL Soft at library (a path or file name, UTF-8), or under the platform's usual names when library is NULL, and returns its entry points, owned; release them with flight_free_openal_api. The library stays loaded for the life of the process. Returns NULL when no library opens, one lacks a core entry point (flight_explain_openal_api says which), invalid UTF-8, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_openal_api|flight_media_openal::OpenAlApi"]
#[doc = "flight-ffi nullable|library"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_load_openal_api(
    library: *const std::ffi::c_char,
) -> *mut flight_media_openal::OpenAlApi {
    let library = if library.is_null() {
        None
    } else {
        match unsafe { ffi_c_str(library) } {
            Some(name) => Some(name.to_string()),
            None => return std::ptr::null_mut(),
        }
    };
    let Ok(Some(api)) =
        std::panic::catch_unwind(|| flight_media_openal::load_openal_api(library.as_deref()))
    else {
        return std::ptr::null_mut();
    };
    return Box::into_raw(Box::new(api));
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Runs the engine's per-frame work on the calling thread: advances bus fades, refills and reports streams, and runs the listeners of voices that finished. It runs outside every Flight lock, so a listener may call any host function, including destroying this host. NULL, a destroyed, unknown or foreign handle is a no-op; a contained panic stops the pump."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_openal_audio_host(host: *mut FfiOpenAlAudioHostHandle) {
    let Some(host) = ffi_openal_audio_host(host) else {
        return;
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_media_openal::pump_openal_audio_host(&host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns a new AudioEffectRef handle sharing the environment reverb the handle names, for flight_set_audio_bus_effects and the explain queries; the caller keeps and still frees its own handle. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_effect_ref|flight_sdk::AudioEffectRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_upcast_openal_environment_reverb_effect(
    handle: *const flight_sdk::Ref<flight_media_openal::OpenAlEnvironmentReverbEffect>,
) -> *mut flight_sdk::AudioEffectRef {
    let Some(effect) = (unsafe { handle.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let shared: flight_sdk::AudioEffectRef = effect.clone();
    return Box::into_raw(Box::new(shared));
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns how much faster the highs die than the whole tail (0.1 to 2), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_decay_hf_ratio(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .decay_hf_ratio
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets how much faster the highs die than the whole tail; the engine holds it to 0.1 to 2. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_decay_hf_ratio(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .decay_hf_ratio = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the seconds for the late tail to fall by 60 dB (0.1 to 20), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_decay_time(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .decay_time
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the seconds for the late tail to fall by 60 dB; the engine holds it to 0.1 to 20. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_decay_time(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .decay_time = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the late tail's modal density (0 to 1), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_density(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .density
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the late tail's modal density; the engine holds it to 0 to 1. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_density(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .density = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the late tail's echo density (0 to 1), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_diffusion(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .diffusion
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the late tail's echo density; the engine holds it to 0 to 1. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_diffusion(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .diffusion = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the level of the whole tail (0 to 1), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_gain(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .gain
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the level of the whole tail; the engine holds it to 0 to 1. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_gain(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .gain = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the tail's high-frequency level relative to its gain (0 to 1), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_gain_hf(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .gain_hf
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the tail's high-frequency level relative to its gain; the engine holds it to 0 to 1. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_gain_hf(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .gain_hf = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the seconds between the early reflections and the late tail (0 to 0.1), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_late_reverb_delay(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .late_reverb_delay
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the seconds between the early reflections and the late tail; the engine holds it to 0 to 0.1. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_late_reverb_delay(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .late_reverb_delay = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the late tail's level relative to the gain (0 to 10), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_late_reverb_gain(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .late_reverb_gain
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the late tail's level relative to the gain; the engine holds it to 0 to 10. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_late_reverb_gain(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .late_reverb_gain = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the seconds between the dry sound and the first reflection (0 to 0.3), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_reflections_delay(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .reflections_delay
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the seconds between the dry sound and the first reflection; the engine holds it to 0 to 0.3. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_reflections_delay(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .reflections_delay = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns the early reflections' level relative to the gain (0 to 3.16), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_reflections_gain(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .reflections_gain
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets the early reflections' level relative to the gain; the engine holds it to 0 to 3.16. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_reflections_gain(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .reflections_gain = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Returns how fast the tail fades with the emitter's distance (0 to 10), or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_openal_environment_reverb_effect_room_rolloff_factor(effect: *const std::ffi::c_void) -> f32 {
    return unsafe { ffi_openal_environment_reverb(effect) }.map_or(0.0, |effect| {
        effect
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .room_rolloff_factor
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_OPENAL"]
#[doc = "flight-ffi contract|Sets how fast the tail fades with the emitter's distance; the engine holds it to 0 to 10. Returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_openal_environment_reverb_effect_room_rolloff_factor(effect: *mut std::ffi::c_void, value: f32) -> f32 {
    let Some(effect) = (unsafe { ffi_openal_environment_reverb(effect) }) else {
        return 0.0;
    };
    effect
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .room_rolloff_factor = value;
    return value;
}
