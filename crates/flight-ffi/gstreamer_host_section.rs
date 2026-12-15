use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-gstreamer",
    feature_env: "CARGO_FEATURE_HOST_GSTREAMER",
    crate_dir: "flight-host-gstreamer-codecs",
    guard: "FLIGHT_HOST_GSTREAMER",
    handle: "FfiGstreamerAudioHostHandle",
    c_handle: "FlightGstreamerAudioHost",
    lowerings: &[
        (
            "create_gstreamer_audio_host",
            "flight_create_gstreamer_audio_host",
        ),
        (
            "create_gstreamer_audio_host_options",
            "flight_create_gstreamer_audio_host_options",
        ),
        (
            "create_gstreamer_video_stream_codec_registration",
            "flight_create_gstreamer_video_stream_codec_registration",
        ),
        (
            "dispose_gstreamer_audio_host",
            "flight_dispose_gstreamer_audio_host",
        ),
        ("explain_gstreamer_api", "flight_explain_gstreamer_api"),
        (
            "explain_gstreamer_audio_host_decode",
            "flight_explain_gstreamer_audio_host_decode",
        ),
        (
            "explain_gstreamer_audio_host_options",
            "flight_explain_gstreamer_audio_host_options",
        ),
        (
            "get_gstreamer_audio_host_codec_capability",
            "flight_get_gstreamer_audio_host_codec_capability",
        ),
        (
            "get_gstreamer_audio_host_decode_capabilities",
            "flight_get_gstreamer_audio_host_decode_capabilities",
        ),
        (
            "is_gstreamer_audio_host_disposed",
            "flight_is_gstreamer_audio_host_disposed",
        ),
    ],
    lent_carriers: LENT_CARRIERS,
    // The GStreamer section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostAudioCodecCapability",
        "ffi_resolve_gstreamer_lent_codec",
    ),
    (
        "*const flight_sdk::HostAudioDecodeCapabilities",
        "ffi_resolve_gstreamer_lent_decode",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_GSTREAMER_HOST_TOKEN_TAG",
    "FFI_GSTREAMER_DECODE_TOKEN_TAG",
    "FFI_GSTREAMER_CODEC_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings: the owned records' accessors and releases.
const ACCESSORS: &[&str] = &[
    "flight_free_gstreamer_video_stream_codec_registration",
    "flight_free_gstreamer_audio_host_decode_explanation",
    "flight_free_gstreamer_audio_host_options",
    "flight_free_gstreamer_audio_host_options_explanation",
    "flight_get_gstreamer_audio_host_decode_explanation_message",
    "flight_get_gstreamer_audio_host_decode_explanation_reason",
    "flight_get_gstreamer_audio_host_options_explanation_message",
    "flight_get_gstreamer_audio_host_options_explanation_reason",
    "flight_get_gstreamer_audio_host_options_max_channels",
    "flight_get_gstreamer_audio_host_options_max_decoded_samples",
    "flight_get_gstreamer_audio_host_options_max_encoded_bytes",
    "flight_set_gstreamer_audio_host_options_max_channels",
    "flight_set_gstreamer_audio_host_options_max_decoded_samples",
    "flight_set_gstreamer_audio_host_options_max_encoded_bytes",
];

// The releases neither produce nor consume an SDK carrier, so they stay out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &[
    "flight_free_gstreamer_video_stream_codec_registration",
    "flight_free_gstreamer_audio_host_decode_explanation",
    "flight_free_gstreamer_audio_host_options",
    "flight_free_gstreamer_audio_host_options_explanation",
];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "decode_audio_with_gstreamer_audio_host",
            "C decodes through flight_load_audio_resource_from_bytes and the other audio consumers on the lent decode group, which run the same bounded backend",
        ),
        (
            "get_gstreamer_audio_host_provider",
            "provider identity is compared inside Rust; C has no provider carrier",
        ),
        (
            "load_gstreamer_api",
            "the function table never crosses C; each creator and query loads it, and flight_explain_gstreamer_api says why it cannot",
        ),
        (
            "register_gstreamer_video_packet_decoders",
            "C registers the decoders through flight_create_gstreamer_video_stream_codec_registration, which flight_create_gl_video_host_with_stream_codecs and flight_create_wgpu_video_host_with_stream_codecs take",
        ),
        (
            "resolve_gstreamer_audio_format",
            "MIME routing runs inside the decode group and codec capability, which take C's MIME strings",
        ),
    ]
    .into_iter();
}

pub(crate) fn check_exports(exports: &BTreeSet<String>) -> Result<(), String> {
    let expected: BTreeSet<String> = FEATURE
        .lowerings
        .iter()
        .map(|(name, _)| name.to_string())
        .chain(export_policies().map(|(name, _)| name.to_string()))
        .collect();
    let added: Vec<_> = exports.difference(&expected).collect();
    let removed: Vec<_> = expected.difference(exports).collect();
    if added.is_empty() && removed.is_empty() {
        return Ok(());
    }
    return Err(format!(
        "host-gstreamer scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("gstreamer_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("GStreamer host glue parses");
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
        "GStreamer host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-gstreamer {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-gstreamer omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
