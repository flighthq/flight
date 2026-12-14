use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-openal",
    feature_env: "CARGO_FEATURE_HOST_OPENAL",
    crate_dir: "flight-media-openal",
    guard: "FLIGHT_HOST_OPENAL",
    handle: "FfiOpenAlAudioHostHandle",
    c_handle: "FlightOpenAlAudioHost",
    lowerings: &[
        (
            "create_openal_audio_host",
            "flight_create_openal_audio_host",
        ),
        (
            "create_openal_environment_reverb_effect",
            "flight_create_openal_environment_reverb_effect",
        ),
        (
            "destroy_openal_audio_host",
            "flight_destroy_openal_audio_host",
        ),
        ("explain_openal_api", "flight_explain_openal_api"),
        (
            "explain_openal_audio_device",
            "flight_explain_openal_audio_device",
        ),
        (
            "get_openal_audio_host_capabilities",
            "flight_get_openal_audio_host_device_capability",
        ),
        (
            "initialize_openal_environment_reverb_effect",
            "flight_initialize_openal_environment_reverb_effect",
        ),
        (
            "list_openal_output_devices",
            "flight_get_openal_output_device_count",
        ),
        ("load_openal_api", "flight_load_openal_api"),
        ("pump_openal_audio_host", "flight_pump_openal_audio_host"),
    ],
    lent_carriers: LENT_CARRIERS,
    // The OpenAL section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostAudioDeviceCapability",
        "ffi_resolve_openal_audio_device",
    ),
    (
        "*const flight_sdk::HostAudioMixerCapability",
        "ffi_resolve_openal_audio_mixer",
    ),
    (
        "*const flight_sdk::HostAudioStreamCapability",
        "ffi_resolve_openal_audio_stream",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_OPENAL_HOST_TOKEN_TAG",
    "FFI_OPENAL_DEVICE_TOKEN_TAG",
    "FFI_OPENAL_MIXER_TOKEN_TAG",
    "FFI_OPENAL_STREAM_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings: the other lent capabilities, the output
// device names, the reverb descriptor's upcast and fields, and the owned records' releases.
const ACCESSORS: &[&str] = &[
    "flight_free_openal_api",
    "flight_free_openal_environment_reverb_effect_ref",
    "flight_get_openal_audio_host_mixer_capability",
    "flight_get_openal_audio_host_stream_capability",
    "flight_get_openal_environment_reverb_effect_decay_hf_ratio",
    "flight_get_openal_environment_reverb_effect_decay_time",
    "flight_get_openal_environment_reverb_effect_density",
    "flight_get_openal_environment_reverb_effect_diffusion",
    "flight_get_openal_environment_reverb_effect_gain",
    "flight_get_openal_environment_reverb_effect_gain_hf",
    "flight_get_openal_environment_reverb_effect_late_reverb_delay",
    "flight_get_openal_environment_reverb_effect_late_reverb_gain",
    "flight_get_openal_environment_reverb_effect_reflections_delay",
    "flight_get_openal_environment_reverb_effect_reflections_gain",
    "flight_get_openal_environment_reverb_effect_room_rolloff_factor",
    "flight_get_openal_output_device_name",
    "flight_set_openal_environment_reverb_effect_decay_hf_ratio",
    "flight_set_openal_environment_reverb_effect_decay_time",
    "flight_set_openal_environment_reverb_effect_density",
    "flight_set_openal_environment_reverb_effect_diffusion",
    "flight_set_openal_environment_reverb_effect_gain",
    "flight_set_openal_environment_reverb_effect_gain_hf",
    "flight_set_openal_environment_reverb_effect_late_reverb_delay",
    "flight_set_openal_environment_reverb_effect_late_reverb_gain",
    "flight_set_openal_environment_reverb_effect_reflections_delay",
    "flight_set_openal_environment_reverb_effect_reflections_gain",
    "flight_set_openal_environment_reverb_effect_room_rolloff_factor",
    "flight_upcast_openal_environment_reverb_effect",
];

// The releases neither produce nor consume an SDK carrier, so they stay out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &[
    "flight_free_openal_api",
    "flight_free_openal_environment_reverb_effect_ref",
];

pub(crate) fn check_exports(exports: &BTreeSet<String>) -> Result<(), String> {
    let expected: BTreeSet<String> = FEATURE
        .lowerings
        .iter()
        .map(|(name, _)| name.to_string())
        .collect();
    let added: Vec<_> = exports.difference(&expected).collect();
    let removed: Vec<_> = expected.difference(exports).collect();
    if added.is_empty() && removed.is_empty() {
        return Ok(());
    }
    return Err(format!(
        "host-openal scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("openal_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("OpenAL host glue parses");
    let mut surface: Vec<String> = parsed
        .items
        .iter()
        .filter_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            return matches!(function.vis, syn::Visibility::Public(_))
                .then(|| function.sig.ident.to_string());
        })
        .collect();
    let expected: BTreeSet<_> = FEATURE
        .lowerings
        .iter()
        .map(|(_, c)| *c)
        .chain(ACCESSORS.iter().copied())
        .collect();
    assert_eq!(
        surface.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        expected,
        "OpenAL host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-openal {c} <- {rust}"))
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
