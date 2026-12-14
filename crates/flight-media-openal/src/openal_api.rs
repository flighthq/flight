//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, hidden-state) native engine binding: the OpenAL Soft entry points and the enum values its C API defines

use std::ffi::{CStr, c_char, c_void};

/// The OpenAL Soft entry points the engine calls, as plain C function pointers. `load_openal_api`
/// fills it from the shared library at run time, so building Flight never needs OpenAL; a program
/// that links OpenAL Soft itself, or a test, may fill it directly. The extension entry points are
/// `None` when the library does not offer the extension.
#[derive(Clone, Copy)]
pub struct OpenAlApi {
    pub al_auxiliary_effect_slotf: Option<unsafe extern "C" fn(u32, i32, f32)>,
    pub al_auxiliary_effect_sloti: Option<unsafe extern "C" fn(u32, i32, i32)>,
    pub al_buffer_data: unsafe extern "C" fn(u32, i32, *const c_void, i32, i32),
    pub al_delete_auxiliary_effect_slots: Option<unsafe extern "C" fn(i32, *const u32)>,
    pub al_delete_buffers: unsafe extern "C" fn(i32, *const u32),
    pub al_delete_effects: Option<unsafe extern "C" fn(i32, *const u32)>,
    pub al_delete_filters: Option<unsafe extern "C" fn(i32, *const u32)>,
    pub al_delete_sources: unsafe extern "C" fn(i32, *const u32),
    pub al_effectf: Option<unsafe extern "C" fn(u32, i32, f32)>,
    pub al_effecti: Option<unsafe extern "C" fn(u32, i32, i32)>,
    pub al_enable: unsafe extern "C" fn(i32),
    pub al_filterf: Option<unsafe extern "C" fn(u32, i32, f32)>,
    pub al_filteri: Option<unsafe extern "C" fn(u32, i32, i32)>,
    pub al_gen_auxiliary_effect_slots: Option<unsafe extern "C" fn(i32, *mut u32)>,
    pub al_gen_buffers: unsafe extern "C" fn(i32, *mut u32),
    pub al_gen_effects: Option<unsafe extern "C" fn(i32, *mut u32)>,
    pub al_gen_filters: Option<unsafe extern "C" fn(i32, *mut u32)>,
    pub al_gen_sources: unsafe extern "C" fn(i32, *mut u32),
    pub al_get_error: unsafe extern "C" fn() -> i32,
    pub al_get_sourcef: unsafe extern "C" fn(u32, i32, *mut f32),
    pub al_get_sourcei: unsafe extern "C" fn(u32, i32, *mut i32),
    pub al_is_extension_present: unsafe extern "C" fn(*const c_char) -> i8,
    pub al_listener3f: unsafe extern "C" fn(i32, f32, f32, f32),
    pub al_listenerf: unsafe extern "C" fn(i32, f32),
    pub al_listenerfv: unsafe extern "C" fn(i32, *const f32),
    pub al_source3f: unsafe extern "C" fn(u32, i32, f32, f32, f32),
    pub al_source3i: unsafe extern "C" fn(u32, i32, i32, i32, i32),
    pub al_sourcef: unsafe extern "C" fn(u32, i32, f32),
    pub al_sourcefv: unsafe extern "C" fn(u32, i32, *const f32),
    pub al_sourcei: unsafe extern "C" fn(u32, i32, i32),
    pub al_source_pause: unsafe extern "C" fn(u32),
    pub al_source_play: unsafe extern "C" fn(u32),
    pub al_source_queue_buffers: unsafe extern "C" fn(u32, i32, *const u32),
    pub al_source_rewind: unsafe extern "C" fn(u32),
    pub al_source_stop: unsafe extern "C" fn(u32),
    pub al_source_unqueue_buffers: unsafe extern "C" fn(u32, i32, *mut u32),
    pub alc_close_device: unsafe extern "C" fn(*mut c_void) -> i8,
    pub alc_create_context: unsafe extern "C" fn(*mut c_void, *const i32) -> *mut c_void,
    pub alc_destroy_context: unsafe extern "C" fn(*mut c_void),
    pub alc_device_pause_soft: Option<unsafe extern "C" fn(*mut c_void)>,
    pub alc_device_resume_soft: Option<unsafe extern "C" fn(*mut c_void)>,
    pub alc_get_integer64v_soft: Option<unsafe extern "C" fn(*mut c_void, i32, i32, *mut i64)>,
    pub alc_get_integerv: unsafe extern "C" fn(*mut c_void, i32, i32, *mut i32),
    pub alc_get_string: unsafe extern "C" fn(*mut c_void, i32) -> *const c_char,
    pub alc_is_extension_present: unsafe extern "C" fn(*mut c_void, *const c_char) -> i8,
    pub alc_make_context_current: unsafe extern "C" fn(*mut c_void) -> i8,
    pub alc_open_device: unsafe extern "C" fn(*const c_char) -> *mut c_void,
}

/// Why `load_openal_api` found no usable OpenAL Soft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenAlApiExplanationReason {
    Ready,
    /// No OpenAL shared library could be opened under the given or the platform's usual names.
    LibraryMissing,
    /// A library opened but lacks a core entry point, so it is not OpenAL.
    EntryPointMissing,
}

/// Why `load_openal_api` returns `None` for `library`, or `Ready` when it returns a table.
pub fn explain_openal_api(library: Option<&str>) -> OpenAlApiExplanationReason {
    return match open_openal_library(library) {
        None => OpenAlApiExplanationReason::LibraryMissing,
        Some(opened) => match read_openal_api(&opened) {
            Some(_) => OpenAlApiExplanationReason::Ready,
            None => OpenAlApiExplanationReason::EntryPointMissing,
        },
    };
}

/// Opens OpenAL Soft at `library`, or under the platform's usual names when `None`, and reads its
/// entry points. `None` when no library opens or one lacks a core entry point; `explain_openal_api`
/// says which. The library stays loaded for the life of the process, because the returned pointers
/// would dangle if it were unloaded.
pub fn load_openal_api(library: Option<&str>) -> Option<OpenAlApi> {
    let opened = open_openal_library(library)?;
    let api = read_openal_api(&opened)?;
    // The table holds raw pointers into the library; leaking the handle keeps them valid.
    std::mem::forget(opened);
    return Some(api);
}

fn open_openal_library(library: Option<&str>) -> Option<libloading::Library> {
    let names: Vec<&str> = match library {
        Some(name) => vec![name],
        None => OPENAL_LIBRARY_NAMES.to_vec(),
    };
    for name in names {
        // SAFETY: opening OpenAL runs only its own initialisers, which have no preconditions.
        if let Ok(opened) = unsafe { libloading::Library::new(name) } {
            return Some(opened);
        }
    }
    return None;
}

// Reads every core entry point, failing when one is absent, then the extension entry points through
// the library's own proc-address lookups.
fn read_openal_api(library: &libloading::Library) -> Option<OpenAlApi> {
    macro_rules! core {
        ($name:literal) => {
            // SAFETY: the symbol is declared with the signature the OpenAL C API gives it.
            *unsafe { library.get(concat!($name, "\0").as_bytes()) }.ok()?
        };
    }
    let al_get_proc_address: unsafe extern "C" fn(*const c_char) -> *mut c_void =
        core!("alGetProcAddress");
    let alc_get_proc_address: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void =
        core!("alcGetProcAddress");
    macro_rules! al_extension {
        ($name:literal) => {{
            // SAFETY: a non-null proc address has the signature the extension defines for the name.
            let address = unsafe { al_get_proc_address(concat!($name, "\0").as_ptr().cast()) };
            if address.is_null() {
                None
            } else {
                Some(unsafe { std::mem::transmute_copy(&address) })
            }
        }};
    }
    macro_rules! alc_extension {
        ($name:literal) => {{
            // SAFETY: as for `al_extension`; a null device asks for a library-wide entry point.
            let address = unsafe {
                alc_get_proc_address(std::ptr::null_mut(), concat!($name, "\0").as_ptr().cast())
            };
            if address.is_null() {
                None
            } else {
                Some(unsafe { std::mem::transmute_copy(&address) })
            }
        }};
    }
    return Some(OpenAlApi {
        al_auxiliary_effect_slotf: al_extension!("alAuxiliaryEffectSlotf"),
        al_auxiliary_effect_sloti: al_extension!("alAuxiliaryEffectSloti"),
        al_buffer_data: core!("alBufferData"),
        al_delete_auxiliary_effect_slots: al_extension!("alDeleteAuxiliaryEffectSlots"),
        al_delete_buffers: core!("alDeleteBuffers"),
        al_delete_effects: al_extension!("alDeleteEffects"),
        al_delete_filters: al_extension!("alDeleteFilters"),
        al_delete_sources: core!("alDeleteSources"),
        al_effectf: al_extension!("alEffectf"),
        al_effecti: al_extension!("alEffecti"),
        al_enable: core!("alEnable"),
        al_filterf: al_extension!("alFilterf"),
        al_filteri: al_extension!("alFilteri"),
        al_gen_auxiliary_effect_slots: al_extension!("alGenAuxiliaryEffectSlots"),
        al_gen_buffers: core!("alGenBuffers"),
        al_gen_effects: al_extension!("alGenEffects"),
        al_gen_filters: al_extension!("alGenFilters"),
        al_gen_sources: core!("alGenSources"),
        al_get_error: core!("alGetError"),
        al_get_sourcef: core!("alGetSourcef"),
        al_get_sourcei: core!("alGetSourcei"),
        al_is_extension_present: core!("alIsExtensionPresent"),
        al_listener3f: core!("alListener3f"),
        al_listenerf: core!("alListenerf"),
        al_listenerfv: core!("alListenerfv"),
        al_source3f: core!("alSource3f"),
        al_source3i: core!("alSource3i"),
        al_sourcef: core!("alSourcef"),
        al_sourcefv: core!("alSourcefv"),
        al_sourcei: core!("alSourcei"),
        al_source_pause: core!("alSourcePause"),
        al_source_play: core!("alSourcePlay"),
        al_source_queue_buffers: core!("alSourceQueueBuffers"),
        al_source_rewind: core!("alSourceRewind"),
        al_source_stop: core!("alSourceStop"),
        al_source_unqueue_buffers: core!("alSourceUnqueueBuffers"),
        alc_close_device: core!("alcCloseDevice"),
        alc_create_context: core!("alcCreateContext"),
        alc_destroy_context: core!("alcDestroyContext"),
        alc_device_pause_soft: alc_extension!("alcDevicePauseSOFT"),
        alc_device_resume_soft: alc_extension!("alcDeviceResumeSOFT"),
        alc_get_integer64v_soft: alc_extension!("alcGetInteger64vSOFT"),
        alc_get_integerv: core!("alcGetIntegerv"),
        alc_get_string: core!("alcGetString"),
        alc_is_extension_present: core!("alcIsExtensionPresent"),
        alc_make_context_current: core!("alcMakeContextCurrent"),
        alc_open_device: core!("alcOpenDevice"),
    });
}

/// Reads a NUL-separated, double-NUL-terminated ALC string list into owned names.
pub(crate) fn read_openal_string_list(list: *const c_char) -> Vec<String> {
    let mut names = Vec::new();
    if list.is_null() {
        return names;
    }
    let mut cursor = list;
    loop {
        // SAFETY: the list is NUL-separated and ends with an empty string, per the ALC contract.
        let name = unsafe { CStr::from_ptr(cursor) };
        let bytes = name.to_bytes();
        if bytes.is_empty() {
            return names;
        }
        names.push(String::from_utf8_lossy(bytes).into_owned());
        // SAFETY: stepping past this name's terminator lands on the next name or the final empty one.
        cursor = unsafe { cursor.add(bytes.len() + 1) };
    }
}

// The OpenAL C API's enum values the engine uses: facts of the published interface.
pub(crate) const AL_AUXILIARY_SEND_FILTER: i32 = 0x20006;
pub(crate) const AL_BUFFERS_PROCESSED: i32 = 0x1016;
pub(crate) const AL_CONE_INNER_ANGLE: i32 = 0x1001;
pub(crate) const AL_CONE_OUTER_ANGLE: i32 = 0x1002;
pub(crate) const AL_CONE_OUTER_GAIN: i32 = 0x1022;
pub(crate) const AL_DIRECT_FILTER: i32 = 0x20005;
pub(crate) const AL_DIRECTION: i32 = 0x1005;
pub(crate) const AL_EAXREVERB_DECAY_HFRATIO: i32 = 0x0007;
pub(crate) const AL_EAXREVERB_DECAY_TIME: i32 = 0x0006;
pub(crate) const AL_EAXREVERB_DENSITY: i32 = 0x0001;
pub(crate) const AL_EAXREVERB_DIFFUSION: i32 = 0x0002;
pub(crate) const AL_EAXREVERB_GAIN: i32 = 0x0003;
pub(crate) const AL_EAXREVERB_GAINHF: i32 = 0x0004;
pub(crate) const AL_EAXREVERB_LATE_REVERB_DELAY: i32 = 0x000D;
pub(crate) const AL_EAXREVERB_LATE_REVERB_GAIN: i32 = 0x000C;
pub(crate) const AL_EAXREVERB_REFLECTIONS_DELAY: i32 = 0x000A;
pub(crate) const AL_EAXREVERB_REFLECTIONS_GAIN: i32 = 0x0009;
pub(crate) const AL_EAXREVERB_ROOM_ROLLOFF_FACTOR: i32 = 0x0016;
pub(crate) const AL_EFFECT_EAXREVERB: i32 = 0x8000;
pub(crate) const AL_EFFECT_TYPE: i32 = 0x8001;
pub(crate) const AL_EFFECTSLOT_EFFECT: i32 = 0x0001;
pub(crate) const AL_EXPONENT_DISTANCE_CLAMPED: i32 = 0xD006;
pub(crate) const AL_FILTER_LOWPASS: i32 = 0x0001;
pub(crate) const AL_FILTER_TYPE: i32 = 0x8001;
pub(crate) const AL_FORMAT_MONO_FLOAT32: i32 = 0x10010;
pub(crate) const AL_FORMAT_STEREO_FLOAT32: i32 = 0x10011;
pub(crate) const AL_GAIN: i32 = 0x100A;
pub(crate) const AL_INVERSE_DISTANCE_CLAMPED: i32 = 0xD002;
pub(crate) const AL_LINEAR_DISTANCE_CLAMPED: i32 = 0xD004;
pub(crate) const AL_LOWPASS_GAIN: i32 = 0x0001;
pub(crate) const AL_LOWPASS_GAINHF: i32 = 0x0002;
pub(crate) const AL_MAX_DISTANCE: i32 = 0x1023;
pub(crate) const AL_ORIENTATION: i32 = 0x100F;
pub(crate) const AL_PITCH: i32 = 0x1003;
pub(crate) const AL_PLAYING: i32 = 0x1012;
pub(crate) const AL_POSITION: i32 = 0x1004;
pub(crate) const AL_REFERENCE_DISTANCE: i32 = 0x1020;
pub(crate) const AL_ROLLOFF_FACTOR: i32 = 0x1021;
pub(crate) const AL_SEC_OFFSET: i32 = 0x1024;
pub(crate) const AL_SOURCE_DISTANCE_MODEL: i32 = 0x0200;
pub(crate) const AL_SOURCE_RELATIVE: i32 = 0x0202;
pub(crate) const AL_SOURCE_SPATIALIZE_SOFT: i32 = 0x1214;
pub(crate) const AL_SOURCE_STATE: i32 = 0x1010;
pub(crate) const AL_STEREO_ANGLES: i32 = 0x1030;
pub(crate) const AL_BUFFER: i32 = 0x1009;
pub(crate) const ALC_ALL_DEVICES_SPECIFIER: i32 = 0x1013;
pub(crate) const ALC_DEVICE_CLOCK_SOFT: i32 = 0x1600;
pub(crate) const ALC_DEVICE_SPECIFIER: i32 = 0x1005;
pub(crate) const ALC_FREQUENCY: i32 = 0x1007;
pub(crate) const ALC_MAX_AUXILIARY_SENDS: i32 = 0x20003;

#[cfg(target_os = "linux")]
const OPENAL_LIBRARY_NAMES: &[&str] = &["libopenal.so.1", "libopenal.so"];
#[cfg(target_os = "macos")]
const OPENAL_LIBRARY_NAMES: &[&str] = &["libopenal.1.dylib", "libopenal.dylib"];
#[cfg(target_os = "windows")]
const OPENAL_LIBRARY_NAMES: &[&str] = &["OpenAL32.dll", "soft_oal.dll"];
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
const OPENAL_LIBRARY_NAMES: &[&str] = &["libopenal.so.1", "libopenal.so"];
