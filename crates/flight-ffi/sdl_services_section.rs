use std::collections::BTreeSet;

use super::{HostFeature, HostSection, SDL_FEATURE};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-sdl-services",
    feature_env: "CARGO_FEATURE_HOST_SDL_SERVICES",
    crate_dir: "flight-host-sdl",
    guard: "FLIGHT_HOST_SDL_SERVICES",
    handle: "FfiSdlServiceHostHandle",
    c_handle: "FlightSdlServiceHost",
    lowerings: &[
        (
            "get_sdl_preferred_locale",
            "flight_get_sdl_service_preferred_locale",
        ),
        ("get_sdl_user_folder", "flight_get_sdl_service_user_folder"),
        (
            "capture_sdl_service_audio",
            "flight_capture_sdl_service_audio",
        ),
        (
            "explain_sdl_service_failure",
            "flight_explain_sdl_service_failure",
        ),
        (
            "get_sdl_service_audio_device_status",
            "flight_get_sdl_service_audio_device_status",
        ),
        (
            "capture_sdl_service_audio",
            "flight_get_sdl_service_audio_capture_length",
        ),
        (
            "capture_sdl_service_audio",
            "flight_get_sdl_service_audio_capture_sample",
        ),
        ("create_sdl_service_host", "flight_create_sdl_service_host"),
        (
            "destroy_sdl_service_host",
            "flight_destroy_sdl_service_host",
        ),
        (
            "get_sdl_service_audio_capabilities",
            "flight_get_sdl_service_host_audio_device",
        ),
        (
            "get_sdl_service_audio_capabilities",
            "flight_get_sdl_service_host_audio_mixer",
        ),
        (
            "get_sdl_service_audio_capabilities",
            "flight_get_sdl_service_host_audio_stream",
        ),
        (
            "get_sdl_service_clipboard_capabilities",
            "flight_get_sdl_service_host_clipboard_change",
        ),
        (
            "get_sdl_service_clipboard_capabilities",
            "flight_get_sdl_service_host_clipboard_text",
        ),
        (
            "get_sdl_service_dialog_capabilities",
            "flight_get_sdl_service_host_directory_open_dialog",
        ),
        (
            "get_sdl_service_dialog_capabilities",
            "flight_get_sdl_service_host_file_open_dialog",
        ),
        (
            "get_sdl_service_dialog_capabilities",
            "flight_get_sdl_service_host_file_save_dialog",
        ),
        (
            "get_sdl_service_dialog_capabilities",
            "flight_get_sdl_service_host_message_dialog",
        ),
        (
            "get_sdl_service_file_system_capabilities",
            "flight_get_sdl_service_host_file_system",
        ),
        (
            "set_sdl_service_gamepad_raw_mapped",
            "flight_set_sdl_service_host_gamepad_raw_mapped",
        ),
        (
            "get_sdl_service_gamepad_connection",
            "flight_get_sdl_service_host_gamepad_instance_id",
        ),
        (
            "get_sdl_service_gamepad_connection",
            "flight_get_sdl_service_host_gamepad_axis_count",
        ),
        (
            "get_sdl_service_gamepad_connection",
            "flight_get_sdl_service_host_gamepad_button_count",
        ),
        (
            "get_sdl_service_gamepad_connection",
            "flight_get_sdl_service_host_gamepad_hat_count",
        ),
        (
            "get_sdl_service_gamepad_connection",
            "flight_get_sdl_service_host_gamepad_model_id",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_count",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_kind",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_slot",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_instance_id",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_index",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_value",
        ),
        (
            "get_sdl_service_gamepad_events",
            "flight_get_sdl_service_host_gamepad_event_time_stamp",
        ),
        (
            "get_sdl_service_gamepad_input_ingress_capability",
            "flight_get_sdl_service_host_gamepad_input_ingress",
        ),
        (
            "get_sdl_service_gamepad_input_source",
            "flight_get_sdl_service_host_gamepad_input_source",
        ),
        (
            "get_sdl_service_gamepad_rumble_capability",
            "flight_get_sdl_service_host_gamepad_rumble",
        ),
        (
            "get_sdl_service_power_keep_awake_capability",
            "flight_get_sdl_service_host_power_keep_awake",
        ),
        (
            "get_sdl_service_preferences_capabilities",
            "flight_get_sdl_service_host_preferences",
        ),
        (
            "get_sdl_service_preferences_capabilities",
            "flight_get_sdl_service_host_preferences_change",
        ),
        (
            "get_sdl_service_spawn_capability",
            "flight_get_sdl_service_host_spawn",
        ),
        (
            "get_sdl_service_timer_capability",
            "flight_get_sdl_service_host_timer",
        ),
        (
            "get_sdl_service_software_audio_mixer",
            "flight_is_sdl_service_audio_effect_registered",
        ),
        (
            "get_sdl_service_software_audio_mixer",
            "flight_register_sdl_service_audio_effect_processor",
        ),
        (
            "get_sdl_service_software_audio_mixer",
            "flight_set_sdl_service_audio_builtin_enabled",
        ),
        ("pump_sdl_service_host", "flight_pump_sdl_service_host"),
    ],
    lent_carriers: &[
        (
            "*const flight_sdk::HostAudioDeviceCapability",
            "ffi_resolve_sdl_service_audio_device",
        ),
        (
            "*const flight_sdk::HostAudioMixerCapability",
            "ffi_resolve_sdl_service_audio_mixer",
        ),
        (
            "*const flight_sdk::HostAudioStreamCapability",
            "ffi_resolve_sdl_service_audio_stream",
        ),
        (
            "*const flight_sdk::HostClipboardChangeCapability",
            "ffi_resolve_sdl_service_clipboard_change",
        ),
        (
            "*const flight_sdk::HostClipboardTextCapability",
            "ffi_resolve_sdl_service_clipboard_text",
        ),
        (
            "*const flight_sdk::HostDirectoryOpenDialogCapability",
            "ffi_resolve_sdl_service_directory_open_dialog",
        ),
        (
            "*const flight_sdk::HostFileOpenDialogCapability",
            "ffi_resolve_sdl_service_file_open_dialog",
        ),
        (
            "*const flight_sdk::HostFileSaveDialogCapability",
            "ffi_resolve_sdl_service_file_save_dialog",
        ),
        (
            "*const flight_sdk::HostFileSystemCapability",
            "ffi_resolve_sdl_service_file_system",
        ),
        (
            "*const flight_sdk::HostInputIngressCapability",
            "ffi_resolve_sdl_service_gamepad_input_ingress",
        ),
        (
            "*const flight_sdk::HostInputGamepadRumbleCapability",
            "ffi_resolve_sdl_service_gamepad_rumble",
        ),
        (
            "*const flight_sdk::InputIngressSource",
            "ffi_resolve_sdl_service_gamepad_input_source",
        ),
        (
            "*const flight_sdk::HostMessageDialogCapability",
            "ffi_resolve_sdl_service_message_dialog",
        ),
        (
            "*const flight_sdk::HostPowerKeepAwakeCapability",
            "ffi_resolve_sdl_service_power_keep_awake",
        ),
        (
            "*const flight_sdk::HostPreferencesCapability",
            "ffi_resolve_sdl_service_preferences",
        ),
        (
            "*const flight_sdk::HostPreferencesChangeCapability",
            "ffi_resolve_sdl_service_preferences_change",
        ),
        (
            "*const flight_sdk::HostSpawnCapability",
            "ffi_resolve_sdl_service_spawn",
        ),
        (
            "*const flight_sdk::HostTimerCapability",
            "ffi_resolve_sdl_service_timer",
        ),
    ],
    excluded: &[
        (
            "create_sdl_service_host_options",
            "the C constructor accepts the two option values",
        ),
        (
            "explain_sdl_audio_handle",
            "the C surface uses the audio device handle contract",
        ),
    ],
    token_names: &[
        "FFI_SDL_SERVICE_HOST_TOKEN_TAG",
        "FFI_SDL_SERVICE_CARRIER_TOKEN_TAG",
    ],
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

pub(crate) fn check_exports(exports: &BTreeSet<String>) -> Result<(), String> {
    // The service and GL owners share a Rust crate, so account for the union at the scan boundary.
    let expected: BTreeSet<_> = SDL_FEATURE
        .lowerings
        .iter()
        .chain(SDL_FEATURE.excluded.iter())
        .chain(FEATURE.lowerings.iter())
        .chain(FEATURE.excluded.iter())
        .map(|(name, _)| name.to_string())
        .collect();
    let added: Vec<_> = exports.difference(&expected).collect();
    let removed: Vec<_> = expected.difference(exports).collect();
    if added.is_empty() && removed.is_empty() {
        return Ok(());
    }
    Err(format!(
        "host-sdl-services scan changed: unaccounted {added:?}, missing {removed:?}"
    ))
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("sdl_services_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("SDL services host glue parses");
    let mut surface: Vec<String> = parsed
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            matches!(function.vis, syn::Visibility::Public(_))
                .then(|| function.sig.ident.to_string())
        })
        .collect();
    let releases = [
        "flight_free_sdl_service_host",
        "flight_free_sdl_service_audio_capture",
    ];
    let expected: BTreeSet<_> = FEATURE
        .lowerings
        .iter()
        .map(|(_, name)| *name)
        .chain(releases)
        .collect();
    assert_eq!(
        surface.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        expected
    );
    surface.retain(|name| !releases.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-sdl-services {c} <- {rust}"))
        .chain(
            FEATURE
                .excluded
                .iter()
                .map(|(name, reason)| format!("host-sdl-services omitted {name}: {reason}")),
        )
        .collect();
    HostSection {
        output,
        surface,
        report,
    }
}
