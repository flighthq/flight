use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-videotoolbox",
    feature_env: "CARGO_FEATURE_HOST_VIDEOTOOLBOX",
    crate_dir: "flight-host-videotoolbox-codecs",
    guard: "FLIGHT_HOST_VIDEOTOOLBOX",
    // The section lends no host object: its registration crosses as an owned opaque pointer.
    handle: "",
    c_handle: "",
    lowerings: &[
        (
            "create_videotoolbox_video_stream_codec_registration",
            "flight_create_videotoolbox_video_stream_codec_registration",
        ),
        (
            "explain_videotoolbox_api",
            "flight_explain_videotoolbox_api",
        ),
    ],
    lent_carriers: &[],
    // The VideoToolbox section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: &[],
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

// The C functions the glue emits beyond the lowerings: the registration's release.
const ACCESSORS: &[&str] = &["flight_free_videotoolbox_video_stream_codec_registration"];

// The release neither produces nor consumes an SDK carrier, so it stays out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &["flight_free_videotoolbox_video_stream_codec_registration"];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "load_videotoolbox_api",
            "the function table never crosses C; the creator and query load it, and flight_explain_videotoolbox_api says why it cannot",
        ),
        (
            "register_videotoolbox_video_packet_decoders",
            "C registers the decoders through flight_create_videotoolbox_video_stream_codec_registration, which flight_create_gl_video_host_with_stream_codecs and flight_create_wgpu_video_host_with_stream_codecs take",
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
        "host-videotoolbox scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("videotoolbox_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("VideoToolbox host glue parses");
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
        "VideoToolbox host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-videotoolbox {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-videotoolbox omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
