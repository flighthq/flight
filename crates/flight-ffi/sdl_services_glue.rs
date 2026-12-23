// The SDL service owner is creator-thread-only. Tokens are never dereferenced.
pub struct FfiSdlServiceHostHandle {
    _private: [u8; 0],
}

#[derive(Clone)]
enum FfiSdlServiceCarrier {
    AudioDevice(flight_sdk::HostAudioDeviceCapability),
    AudioMixer(flight_sdk::HostAudioMixerCapability),
    AudioStream(flight_sdk::HostAudioStreamCapability),
    ClipboardChange(flight_sdk::HostClipboardChangeCapability),
    ClipboardText(flight_sdk::HostClipboardTextCapability),
    DirectoryOpenDialog(flight_sdk::HostDirectoryOpenDialogCapability),
    FileOpenDialog(flight_sdk::HostFileOpenDialogCapability),
    FileSaveDialog(flight_sdk::HostFileSaveDialogCapability),
    FileSystem(flight_sdk::HostFileSystemCapability),
    GamepadInput(flight_sdk::HostInputIngressCapability),
    GamepadRumble(flight_sdk::HostInputGamepadRumbleCapability),
    GamepadSource(flight_sdk::InputIngressSource),
    MessageDialog(flight_sdk::HostMessageDialogCapability),
    PowerKeepAwake(flight_sdk::HostPowerKeepAwakeCapability),
    Preferences(flight_sdk::HostPreferencesCapability),
    PreferencesChange(flight_sdk::HostPreferencesChangeCapability),
    Spawn(flight_sdk::HostSpawnCapability),
    Timer(flight_sdk::HostTimerCapability),
}

struct FfiSdlServiceEntry {
    host: std::cell::RefCell<Option<flight_host_sdl::SdlServiceHost>>,
    carriers: Vec<(usize, FfiSdlServiceCarrier)>,
}

std::thread_local! {
    static FFI_SDL_SERVICE_HOSTS: std::cell::RefCell<std::collections::BTreeMap<usize, std::rc::Rc<FfiSdlServiceEntry>>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

fn ffi_find_sdl_service_host(token: usize) -> Option<std::rc::Rc<FfiSdlServiceEntry>> {
    if !ffi_is_registry_token(token, FFI_SDL_SERVICE_HOST_TOKEN_TAG) {
        return None;
    }
    FFI_SDL_SERVICE_HOSTS
        .try_with(|hosts| hosts.try_borrow().ok()?.get(&token).cloned())
        .ok()
        .flatten()
}

fn ffi_find_sdl_service_carrier(token: usize) -> Option<FfiSdlServiceCarrier> {
    if !ffi_is_registry_token(token, FFI_SDL_SERVICE_CARRIER_TOKEN_TAG) {
        return None;
    }
    FFI_SDL_SERVICE_HOSTS
        .try_with(|hosts| {
            hosts.try_borrow().ok()?.values().find_map(|entry| {
                entry
                    .carriers
                    .iter()
                    .find_map(|(candidate, carrier)| (*candidate == token).then(|| carrier.clone()))
            })
        })
        .ok()
        .flatten()
}

fn ffi_sdl_service_operation<T>(operation: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation))
        .ok()
        .flatten()
}

fn ffi_resolve_sdl_service_audio_device(
    handle: *const flight_sdk::HostAudioDeviceCapability,
) -> Option<flight_sdk::HostAudioDeviceCapability> {
    let FfiSdlServiceCarrier::AudioDevice(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_audio_mixer(
    handle: *const flight_sdk::HostAudioMixerCapability,
) -> Option<flight_sdk::HostAudioMixerCapability> {
    let FfiSdlServiceCarrier::AudioMixer(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_audio_stream(
    handle: *const flight_sdk::HostAudioStreamCapability,
) -> Option<flight_sdk::HostAudioStreamCapability> {
    let FfiSdlServiceCarrier::AudioStream(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_clipboard_change(
    handle: *const flight_sdk::HostClipboardChangeCapability,
) -> Option<flight_sdk::HostClipboardChangeCapability> {
    let FfiSdlServiceCarrier::ClipboardChange(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_clipboard_text(
    handle: *const flight_sdk::HostClipboardTextCapability,
) -> Option<flight_sdk::HostClipboardTextCapability> {
    let FfiSdlServiceCarrier::ClipboardText(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_directory_open_dialog(
    handle: *const flight_sdk::HostDirectoryOpenDialogCapability,
) -> Option<flight_sdk::HostDirectoryOpenDialogCapability> {
    let FfiSdlServiceCarrier::DirectoryOpenDialog(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_file_open_dialog(
    handle: *const flight_sdk::HostFileOpenDialogCapability,
) -> Option<flight_sdk::HostFileOpenDialogCapability> {
    let FfiSdlServiceCarrier::FileOpenDialog(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_file_save_dialog(
    handle: *const flight_sdk::HostFileSaveDialogCapability,
) -> Option<flight_sdk::HostFileSaveDialogCapability> {
    let FfiSdlServiceCarrier::FileSaveDialog(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_file_system(
    handle: *const flight_sdk::HostFileSystemCapability,
) -> Option<flight_sdk::HostFileSystemCapability> {
    let FfiSdlServiceCarrier::FileSystem(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_gamepad_input_ingress(
    handle: *const flight_sdk::HostInputIngressCapability,
) -> Option<flight_sdk::HostInputIngressCapability> {
    let FfiSdlServiceCarrier::GamepadInput(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_gamepad_rumble(
    handle: *const flight_sdk::HostInputGamepadRumbleCapability,
) -> Option<flight_sdk::HostInputGamepadRumbleCapability> {
    let FfiSdlServiceCarrier::GamepadRumble(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_gamepad_input_source(
    handle: *const flight_sdk::InputIngressSource,
) -> Option<flight_sdk::InputIngressSource> {
    let FfiSdlServiceCarrier::GamepadSource(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_message_dialog(
    handle: *const flight_sdk::HostMessageDialogCapability,
) -> Option<flight_sdk::HostMessageDialogCapability> {
    let FfiSdlServiceCarrier::MessageDialog(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_power_keep_awake(
    handle: *const flight_sdk::HostPowerKeepAwakeCapability,
) -> Option<flight_sdk::HostPowerKeepAwakeCapability> {
    let FfiSdlServiceCarrier::PowerKeepAwake(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_preferences(
    handle: *const flight_sdk::HostPreferencesCapability,
) -> Option<flight_sdk::HostPreferencesCapability> {
    let FfiSdlServiceCarrier::Preferences(carrier) = ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_preferences_change(
    handle: *const flight_sdk::HostPreferencesChangeCapability,
) -> Option<flight_sdk::HostPreferencesChangeCapability> {
    let FfiSdlServiceCarrier::PreferencesChange(carrier) =
        ffi_find_sdl_service_carrier(handle.addr())?
    else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_spawn(
    handle: *const flight_sdk::HostSpawnCapability,
) -> Option<flight_sdk::HostSpawnCapability> {
    let FfiSdlServiceCarrier::Spawn(carrier) = ffi_find_sdl_service_carrier(handle.addr())? else {
        return None;
    };
    Some(carrier)
}

fn ffi_resolve_sdl_service_timer(
    handle: *const flight_sdk::HostTimerCapability,
) -> Option<flight_sdk::HostTimerCapability> {
    let FfiSdlServiceCarrier::Timer(carrier) = ffi_find_sdl_service_carrier(handle.addr())? else {
        return None;
    };
    Some(carrier)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Creates an independent SDL service owner on the native main thread. The caller supplies an absolute storage root and a preferences namespace as borrowed UTF-8 strings. Returns NULL on refusal."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sdl_service_host|FfiSdlServiceHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_service_host(
    storage_root: *const std::ffi::c_char,
    preferences_namespace: *const std::ffi::c_char,
) -> *mut FfiSdlServiceHostHandle {
    ffi_sdl_service_operation(|| {
        if storage_root.is_null() || preferences_namespace.is_null() {
            return None;
        }
        let storage_root = unsafe { std::ffi::CStr::from_ptr(storage_root) }
            .to_str()
            .ok()?;
        let namespace = unsafe { std::ffi::CStr::from_ptr(preferences_namespace) }
            .to_str()
            .ok()?;
        let options =
            flight_host_sdl::create_sdl_service_host_options(storage_root.into(), namespace);
        let host = ffi_sdl_service_result(flight_host_sdl::create_sdl_service_host(&options))?;
        let token = ffi_mint_registry_token(FFI_SDL_SERVICE_HOST_TOKEN_TAG)?;
        let mut carriers = Vec::new();
        let mut lend = |carrier| {
            let token = ffi_mint_registry_token(FFI_SDL_SERVICE_CARRIER_TOKEN_TAG)?;
            carriers.push((token, carrier));
            Some(())
        };
        if let Some(value) = &flight_host_sdl::get_sdl_service_audio_capabilities(&host).device {
            lend(FfiSdlServiceCarrier::AudioDevice(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_audio_capabilities(&host).mixer {
            lend(FfiSdlServiceCarrier::AudioMixer(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_audio_capabilities(&host).stream {
            lend(FfiSdlServiceCarrier::AudioStream(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_clipboard_capabilities(&host).change
        {
            lend(FfiSdlServiceCarrier::ClipboardChange(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_clipboard_capabilities(&host).text {
            lend(FfiSdlServiceCarrier::ClipboardText(value.clone()))?;
        }
        if let Some(value) =
            &flight_host_sdl::get_sdl_service_dialog_capabilities(&host).directory_open
        {
            lend(FfiSdlServiceCarrier::DirectoryOpenDialog(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_dialog_capabilities(&host).file_open
        {
            lend(FfiSdlServiceCarrier::FileOpenDialog(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_dialog_capabilities(&host).file_save
        {
            lend(FfiSdlServiceCarrier::FileSaveDialog(value.clone()))?;
        }
        if let Some(value) =
            &flight_host_sdl::get_sdl_service_file_system_capabilities(&host).access
        {
            lend(FfiSdlServiceCarrier::FileSystem(value.clone()))?;
        }
        lend(FfiSdlServiceCarrier::GamepadInput(
            flight_host_sdl::get_sdl_service_gamepad_input_ingress_capability(&host).clone(),
        ))?;
        lend(FfiSdlServiceCarrier::GamepadRumble(
            flight_host_sdl::get_sdl_service_gamepad_rumble_capability(&host).clone(),
        ))?;
        lend(FfiSdlServiceCarrier::GamepadSource(
            flight_host_sdl::get_sdl_service_gamepad_input_source(&host).clone(),
        ))?;
        if let Some(value) = &flight_host_sdl::get_sdl_service_dialog_capabilities(&host).message {
            lend(FfiSdlServiceCarrier::MessageDialog(value.clone()))?;
        }
        if let Some(value) = flight_host_sdl::get_sdl_service_power_keep_awake_capability(&host) {
            lend(FfiSdlServiceCarrier::PowerKeepAwake(value.clone()))?;
        }
        if let Some(value) = &flight_host_sdl::get_sdl_service_preferences_capabilities(&host).local
        {
            lend(FfiSdlServiceCarrier::Preferences(value.clone()))?;
        }
        if let Some(value) =
            &flight_host_sdl::get_sdl_service_preferences_capabilities(&host).change
        {
            lend(FfiSdlServiceCarrier::PreferencesChange(value.clone()))?;
        }
        lend(FfiSdlServiceCarrier::Spawn(
            flight_host_sdl::get_sdl_service_spawn_capability(&host).clone(),
        ))?;
        lend(FfiSdlServiceCarrier::Timer(
            flight_host_sdl::get_sdl_service_timer_capability(&host).clone(),
        ))?;
        let entry = FfiSdlServiceEntry {
            host: std::cell::RefCell::new(Some(host)),
            carriers,
        };
        FFI_SDL_SERVICE_HOSTS
            .try_with(|hosts| {
                hosts
                    .try_borrow_mut()
                    .ok()?
                    .insert(token, std::rc::Rc::new(entry));
                Some(std::ptr::without_provenance_mut(token))
            })
            .ok()
            .flatten()
    })
    .unwrap_or(std::ptr::null_mut())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Invalidates all lent tokens and releases the SDL service owner on its creator thread. Returns false for a stale, wrong-thread or currently pumping owner."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_sdl_service_host(
    host: *mut FfiSdlServiceHostHandle,
) -> bool {
    ffi_sdl_service_operation(|| {
        let token = host.addr();
        let entry = ffi_find_sdl_service_host(token)?;
        let mut slot = entry.host.try_borrow_mut().ok()?;
        FFI_SDL_SERVICE_HOSTS
            .try_with(|hosts| hosts.try_borrow_mut().ok()?.remove(&token))
            .ok()
            .flatten()?;
        let owner = slot.take()?;
        drop(slot);
        ffi_sdl_service_result(flight_host_sdl::destroy_sdl_service_host(owner))
    })
    .is_some()
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Releases an owned SDL service host on its creator thread. Use flight_destroy_sdl_service_host to check whether teardown succeeded."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_sdl_service_host(host: *mut FfiSdlServiceHostHandle) {
    unsafe { flight_destroy_sdl_service_host(host) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Pumps pending SDL service work on the creator thread. Returns false for a stale, wrong-thread or reentrant call."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_sdl_service_host(host: *mut FfiSdlServiceHostHandle) -> bool {
    ffi_sdl_service_operation(|| {
        let entry = ffi_find_sdl_service_host(host.addr())?;
        let mut slot = entry.host.try_borrow_mut().ok()?;
        ffi_sdl_service_result(flight_host_sdl::pump_sdl_service_host(slot.as_mut()?))
    })
    .is_some()
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable audio device capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_audio_device(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostAudioDeviceCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::AudioDevice(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable audio mixer capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_audio_mixer(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostAudioMixerCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::AudioMixer(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable audio stream capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_audio_stream(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostAudioStreamCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::AudioStream(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable clipboard change capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_clipboard_change(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostClipboardChangeCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::ClipboardChange(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable clipboard text capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_clipboard_text(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostClipboardTextCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::ClipboardText(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable directory open dialog capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_directory_open_dialog(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostDirectoryOpenDialogCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::DirectoryOpenDialog(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable file open dialog capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_file_open_dialog(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostFileOpenDialogCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::FileOpenDialog(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable file save dialog capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_file_save_dialog(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostFileSaveDialogCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::FileSaveDialog(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable file system capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_file_system(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostFileSystemCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::FileSystem(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Enables raw physical input alongside normalized mapped devices on subsequent pumps. Returns false for a refused service host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_service_host_gamepad_raw_mapped(
    host: *mut FfiSdlServiceHostHandle,
    enabled: bool,
) -> bool {
    ffi_sdl_service_operation(|| {
        let entry = ffi_find_sdl_service_host(host.addr())?;
        let mut slot = entry.host.try_borrow_mut().ok()?;
        let owner = slot.as_mut()?;
        Some(flight_host_sdl::set_sdl_service_gamepad_raw_mapped(
            owner, enabled,
        ))
    })
    .unwrap_or(false)
}

std::thread_local! {
    static FFI_SDL_SERVICE_FAILURE: std::cell::RefCell<Option<flight_host_sdl::SdlServiceFailure>> =
        const { std::cell::RefCell::new(None) };
}

fn ffi_record_sdl_service_failure(failure: flight_host_sdl::SdlServiceFailure) {
    let _ = FFI_SDL_SERVICE_FAILURE.try_with(|slot| slot.replace(Some(failure)));
}

fn ffi_sdl_service_result<T>(result: Result<T, flight_host_sdl::SdlServiceFailure>) -> Option<T> {
    result.map_err(ffi_record_sdl_service_failure).ok()
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns a new copy of the last Rust SDL service failure on this thread or NULL if none. Successful calls and rejected C handles leave the last failure unchanged."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_sdl_service_failure() -> *mut std::ffi::c_char {
    ffi_sdl_service_operation(|| {
        let message = FFI_SDL_SERVICE_FAILURE
            .try_with(|slot| {
                slot.borrow()
                    .as_ref()
                    .map(flight_host_sdl::explain_sdl_service_failure)
            })
            .ok()??;
        Some(
            std::ffi::CString::new(message.replace('\0', "\u{fffd}"))
                .ok()?
                .into_raw(),
        )
    })
    .unwrap_or(std::ptr::null_mut())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns 0 for pending, 1 for ready, -1 for invalid device or refused host, or -2 for failed. On failure flight_explain_sdl_service_failure includes the device error. The caller retains the device handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_audio_device_status(
    host: *mut FfiSdlServiceHostHandle,
    device: *const flight_sdk::AudioDeviceHandle,
) -> i32 {
    use flight_host_sdl::SdlAudioDeviceStatus;
    ffi_read_sdl_service(host, |owner| {
        let device = *unsafe { device.as_ref() }?;
        Some(
            match flight_host_sdl::get_sdl_service_audio_device_status(owner, device) {
                SdlAudioDeviceStatus::Invalid => -1,
                SdlAudioDeviceStatus::Pending => 0,
                SdlAudioDeviceStatus::Ready => 1,
                SdlAudioDeviceStatus::Failed(message) => {
                    ffi_record_sdl_service_failure(flight_host_sdl::SdlServiceFailure {
                        kind: flight_host_sdl::SdlServiceFailureKind::Audio,
                        message,
                    });
                    -2
                }
            },
        )
    })
    .unwrap_or(-1)
}

pub struct FfiSdlServiceAudioCaptureHandle(Vec<f32>);

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Renders frame_count stereo frames through the service mixer, advancing playback. Returns an owned capture independent of the device and host, or NULL on a refused handle, unrepresentable sample count or service failure. The caller retains the device."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sdl_service_audio_capture|FfiSdlServiceAudioCaptureHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_capture_sdl_service_audio(
    host: *mut FfiSdlServiceHostHandle,
    device: *const flight_sdk::AudioDeviceHandle,
    frame_count: usize,
) -> *mut FfiSdlServiceAudioCaptureHandle {
    ffi_read_sdl_service(host, |owner| {
        let device = *unsafe { device.as_ref() }?;
        let count = frame_count.checked_mul(2)?;
        std::alloc::Layout::array::<f32>(count).ok()?;
        let samples = ffi_sdl_service_result(flight_host_sdl::capture_sdl_service_audio(
            owner,
            device,
            frame_count,
        ))?;
        Some(Box::into_raw(Box::new(FfiSdlServiceAudioCaptureHandle(
            samples,
        ))))
    })
    .unwrap_or(std::ptr::null_mut())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the number of interleaved stereo samples (two per frame) or zero for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_audio_capture_length(
    capture: *const FfiSdlServiceAudioCaptureHandle,
) -> usize {
    unsafe { capture.as_ref() }.map_or(0, |capture| capture.0.len())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns sample index in interleaved left/right order or zero for NULL or out of range."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_audio_capture_sample(
    capture: *const FfiSdlServiceAudioCaptureHandle,
    index: usize,
) -> f32 {
    unsafe { capture.as_ref() }
        .and_then(|capture| capture.0.get(index))
        .copied()
        .unwrap_or(0.0)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Releases an owned stereo capture exactly once. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_sdl_service_audio_capture(
    capture: *mut FfiSdlServiceAudioCaptureHandle,
) {
    if !capture.is_null() {
        drop(unsafe { Box::from_raw(capture) });
    }
}

fn ffi_read_sdl_service<T>(
    host: *mut FfiSdlServiceHostHandle,
    read: impl FnOnce(&flight_host_sdl::SdlServiceHost) -> Option<T>,
) -> Option<T> {
    ffi_sdl_service_operation(|| {
        let entry = ffi_find_sdl_service_host(host.addr())?;
        let slot = entry.host.try_borrow().ok()?;
        read(slot.as_ref()?)
    })
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the SDL instance id for this connection or -1 for an unavailable value or slot."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_instance_id(
    host: *mut FfiSdlServiceHostHandle,
    gamepad: i32,
) -> i64 {
    ffi_read_sdl_service(host, |owner| {
        let data = flight_host_sdl::get_sdl_service_gamepad_connection(owner, gamepad)?;
        data.instance_id.map(i64::from)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the physical axis count or -1 for an unavailable value or slot."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_axis_count(
    host: *mut FfiSdlServiceHostHandle,
    gamepad: i32,
) -> i64 {
    ffi_read_sdl_service(host, |owner| {
        let data = flight_host_sdl::get_sdl_service_gamepad_connection(owner, gamepad)?;
        data.axis_count.map(i64::from)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the physical button count before hat expansion or -1 for an unavailable value or slot."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_button_count(
    host: *mut FfiSdlServiceHostHandle,
    gamepad: i32,
) -> i64 {
    ffi_read_sdl_service(host, |owner| {
        let data = flight_host_sdl::get_sdl_service_gamepad_connection(owner, gamepad)?;
        data.button_count.map(i64::from)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the physical hat count or -1 for an unavailable value or slot."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_hat_count(
    host: *mut FfiSdlServiceHostHandle,
    gamepad: i32,
) -> i64 {
    ffi_read_sdl_service(host, |owner| {
        let data = flight_host_sdl::get_sdl_service_gamepad_connection(owner, gamepad)?;
        data.hat_count.map(i64::from)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the owned model GUID without a serial. Identical devices can share it. Returns NULL for a refused host or missing slot."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_model_id(
    host: *mut FfiSdlServiceHostHandle,
    gamepad: i32,
) -> *mut std::ffi::c_char {
    ffi_read_sdl_service(host, |owner| {
        let model = flight_host_sdl::get_sdl_service_gamepad_connection(owner, gamepad)?.model_id?;
        Some(std::ffi::CString::new(model).ok()?.into_raw())
    })
    .unwrap_or(std::ptr::null_mut())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Returns the number of remaps and optional physical events in the last pump. Returns zero for a refused host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_count(
    host: *mut FfiSdlServiceHostHandle,
) -> usize {
    ffi_read_sdl_service(host, |owner| {
        Some(flight_host_sdl::get_sdl_service_gamepad_events(owner).len())
    })
    .unwrap_or(0)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event kind (0 remap, 1 raw axis, 2 raw button, 3 raw hat) without consuming it. Returns -1 for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_kind(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> i32 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(event.kind as i32)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event gamepad slot without consuming it. Returns -1 for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_slot(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> i32 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(event.gamepad)
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event connection instance id without consuming it. Returns -1 for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_instance_id(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> i64 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(i64::from(event.instance_id))
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event physical control index without consuming it. Returns -1 for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_index(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> i32 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(i32::from(event.index))
    })
    .unwrap_or(-1)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event signed axis sample, button state or hat mask without consuming it. Returns INT32_MIN for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_value(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> i32 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(event.value)
    })
    .unwrap_or(i32::MIN)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Reads the last pump event timestamp in milliseconds without consuming it. Returns NaN for an invalid host or position."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_event_time_stamp(
    host: *mut FfiSdlServiceHostHandle,
    position: usize,
) -> f64 {
    ffi_read_sdl_service(host, |owner| {
        let event = flight_host_sdl::get_sdl_service_gamepad_events(owner).get(position)?;
        Some(event.time_stamp)
    })
    .unwrap_or(f64::NAN)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable gamepad-only input ingress capability token. Pump the service host on its creator thread once per frame. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_input_ingress(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostInputIngressCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::GamepadInput(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable gamepad rumble capability token, accepted by flight_play_input_gamepad_rumble and flight_reset_input_gamepad_rumble. Requests run on the next flight_pump_sdl_service_host. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_rumble(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostInputGamepadRumbleCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::GamepadRumble(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable input source accepted by the SDL service host gamepad ingress. Returns NULL if the host or source is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_gamepad_input_source(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::InputIngressSource {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::GamepadSource(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable message dialog capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_message_dialog(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostMessageDialogCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::MessageDialog(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable windowless display keep-awake capability token, accepted by flight_acquire_power_keep_awake, flight_release_power_keep_awake and flight_is_power_keep_awake_active. Calls on the creator thread settle at once; calls from other threads settle on the next flight_pump_sdl_service_host. The screen saver returns only once every SDL owner's hold, window host included, is released. Returns NULL if the host is unavailable or SDL video is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_power_keep_awake(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostPowerKeepAwakeCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::PowerKeepAwake(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable preferences capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_preferences(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostPreferencesCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::Preferences(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable preferences change capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_preferences_change(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostPreferencesChangeCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::PreferencesChange(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable spawn capability token. Spawned work runs only on the host's creator thread inside flight_pump_sdl_service_host. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_spawn(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostSpawnCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::Spawn(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Lends the stable timer capability token. Returns NULL if the host or capability is unavailable."]
#[doc = "flight-ffi ownership|borrowed|the SDL service host remains live on its creator thread"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_host_timer(
    host: *mut FfiSdlServiceHostHandle,
) -> *const flight_sdk::HostTimerCapability {
    let Some(entry) = ffi_find_sdl_service_host(host.addr()) else {
        return std::ptr::null();
    };
    entry
        .carriers
        .iter()
        .find_map(|(token, carrier)| {
            matches!(carrier, FfiSdlServiceCarrier::Timer(_))
                .then(|| std::ptr::without_provenance(*token))
        })
        .unwrap_or(std::ptr::null())
}

// A processor owns its state. No caller allocation, release hook or managed object crosses the
// render thread. The callback's code must remain loaded until all installed chains are gone.
struct FfiSdlAudioProcessor {
    process_fn: extern "C" fn(*mut f32, usize, *mut f32, usize, f32),
    update_fn: Option<extern "C" fn(*const f32, usize, *mut f32, usize, f32)>,
    scratch: Vec<f32>,
    sample_rate: f32,
}

impl flight_media_mixer::SoftwareAudioEffectProcessor for FfiSdlAudioProcessor {
    fn process(&mut self, frames: &mut [f32]) {
        (self.process_fn)(
            frames.as_mut_ptr(),
            frames.len() / 2,
            self.scratch.as_mut_ptr(),
            self.scratch.len(),
            self.sample_rate,
        );
    }

    fn update(&mut self, effect: &dyn flight_sdk::AudioEffect, rate: f32) {
        let Some(update) = self.update_fn else { return };
        let any: &dyn std::any::Any = effect;
        // Snapshot scalars on the stack. No descriptor handles or ownership cross the callback.
        let mut apply = |values: &[f32]| {
            update(
                values.as_ptr(),
                values.len(),
                self.scratch.as_mut_ptr(),
                self.scratch.len(),
                rate,
            );
        };
        if let Some(e) = any.downcast_ref::<flight_sdk::AudioFilterEffect>() {
            apply(&[e.filter_type as u32 as f32, e.frequency, e.gain, e.q]);
        } else if let Some(e) = any.downcast_ref::<flight_sdk::AudioDelayEffect>() {
            apply(&[
                e.damping,
                e.delay_time,
                e.feedback,
                e.left_delay_time,
                e.mix,
                e.right_delay_time,
            ]);
        } else if let Some(e) = any.downcast_ref::<flight_sdk::AudioReverbEffect>() {
            apply(&[e.damping, e.decay_time, e.mix, e.pre_delay]);
        } else if let Some(e) = any.downcast_ref::<flight_sdk::AudioCompressorEffect>() {
            apply(&[e.attack, e.knee, e.ratio, e.release, e.threshold]);
        } else {
            apply(&[]);
        }
    }
}

fn ffi_sdl_audio_registry(
    host: *mut FfiSdlServiceHostHandle,
    kind: *const std::ffi::c_char,
    operation: impl FnOnce(&flight_media_mixer::SoftwareAudioMixer, &str) -> bool,
) -> bool {
    ffi_sdl_service_operation(|| {
        let entry = ffi_find_sdl_service_host(host.addr())?;
        let slot = entry.host.try_borrow().ok()?;
        let mixer = flight_host_sdl::get_sdl_service_software_audio_mixer(slot.as_ref()?);
        if kind.is_null() {
            return None;
        }
        let kind = unsafe { std::ffi::CStr::from_ptr(kind) }.to_str().ok()?;
        Some(!kind.is_empty() && operation(mixer, kind))
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Queries this service's mixer on its creator thread. False for an absent kind, invalid UTF-8 or unavailable service."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_sdl_service_audio_effect_registered(
    host: *mut FfiSdlServiceHostHandle,
    kind: *const std::ffi::c_char,
) -> bool {
    ffi_sdl_audio_registry(
        host,
        kind,
        flight_media_mixer::is_software_audio_effect_kind_registered,
    )
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Installs a native processor for future chains. NULL process_fn removes it. Optional update_fn runs at creation and each matching set with parameter floats, count, persistent scratch, scratch count and sample rate. Filter order is type/frequency/gain/q, delay damping/time/feedback/left/mix/right, reverb damping/decay/mix/pre-delay, compressor attack/knee/ratio/release/threshold, other descriptors empty. Each instance receives interleaved stereo floats, frame count, its own persistent zero-initialized scratch floats, scratch count (at most 1048576), and sample rate. Borrow pointers only for this call. Run in place without allocation, blocking or reentry. Keep callback code loaded through service destruction, including after replacement or removal."]
#[doc = "flight-ffi lowering|param|process_fn|static-callback|process_fn"]
#[doc = "flight-ffi lowering|param|update_fn|static-callback|update_fn"]
#[doc = "flight-ffi lowering|typed-callback|process_fn"]
#[doc = "flight-ffi lowering|typed-callback|update_fn"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_sdl_service_audio_effect_processor(
    host: *mut FfiSdlServiceHostHandle,
    kind: *const std::ffi::c_char,
    scratch_length: usize,
    process_fn: Option<extern "C" fn(*mut f32, usize, *mut f32, usize, f32)>,
    update_fn: Option<extern "C" fn(*const f32, usize, *mut f32, usize, f32)>,
) -> bool {
    ffi_sdl_audio_registry(host, kind, |mixer, kind| {
        if scratch_length > 1_048_576 {
            return false;
        }
        let factory = process_fn.map(
            |process_fn| -> flight_media_mixer::SoftwareAudioEffectProcessorFactory {
                std::sync::Arc::new(move |effect, sample_rate| {
                    use flight_media_mixer::SoftwareAudioEffectProcessor;
                    let mut processor = FfiSdlAudioProcessor {
                        process_fn,
                        update_fn,
                        scratch: vec![0.0; scratch_length],
                        sample_rate,
                    };
                    processor.update(effect, sample_rate);
                    Some(Box::new(processor))
                })
            },
        );
        flight_media_mixer::register_software_audio_effect_processor(mixer, kind, factory);
        true
    })
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Restores the named built-in processor for new chains or removes its registration when disabled. Refuses unknown kinds. Existing chains retain their own processors."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_service_audio_builtin_enabled(
    host: *mut FfiSdlServiceHostHandle,
    kind: *const std::ffi::c_char,
    enabled: bool,
) -> bool {
    ffi_sdl_audio_registry(host, kind, |mixer, kind| {
        use flight_media_mixer as engine;
        let factory: engine::SoftwareAudioEffectProcessorFactory = match kind {
            flight_sdk::AUDIO_COMPRESSOR_EFFECT_KIND => {
                std::sync::Arc::new(engine::create_software_audio_compressor_effect_processor)
            }
            flight_sdk::AUDIO_DELAY_EFFECT_KIND => {
                std::sync::Arc::new(engine::create_software_audio_delay_effect_processor)
            }
            flight_sdk::AUDIO_FILTER_EFFECT_KIND => {
                std::sync::Arc::new(engine::create_software_audio_filter_effect_processor)
            }
            flight_sdk::AUDIO_REVERB_EFFECT_KIND => {
                std::sync::Arc::new(engine::create_software_audio_reverb_effect_processor)
            }
            _ => return false,
        };
        engine::register_software_audio_effect_processor(mixer, kind, enabled.then_some(factory));
        true
    })
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Preferred locale in zero-based preference order. Stop at NULL. No event loop or window is required. Free the owned UTF-8 result with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_preferred_locale(index: u32) -> *mut std::ffi::c_char {
    flight_host_sdl::get_sdl_preferred_locale(index)
        .and_then(|value| std::ffi::CString::new(value).ok())
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw)
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL_SERVICES"]
#[doc = "flight-ffi contract|Standard user folder, 0 home, 1 desktop, 2 documents, 3 downloads, 4 music, 5 pictures, 6 public share, 7 saved games, 8 screenshots, 9 templates, 10 videos. NULL for invalid or unavailable folders. No event loop or window is required. Free the owned UTF-8 result with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_service_user_folder(kind: u32) -> *mut std::ffi::c_char {
    flight_host_sdl::get_sdl_user_folder(kind)
        .and_then(|value| std::ffi::CString::new(value).ok())
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw)
}
