use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-video-wgpu",
    feature_env: "CARGO_FEATURE_HOST_VIDEO_WGPU",
    crate_dir: "flight-host-video-wgpu",
    guard: "FLIGHT_HOST_VIDEO_WGPU",
    handle: "FfiWgpuVideoHostHandle",
    c_handle: "FlightWgpuVideoHost",
    lowerings: &[
        (
            "create_wgpu_video_blob",
            "flight_create_wgpu_video_blob_from_bytes",
        ),
        ("create_wgpu_video_host", "flight_create_wgpu_video_host"),
        (
            "create_wgpu_video_host_with_stream_codecs",
            "flight_create_wgpu_video_host_with_stream_codecs",
        ),
        ("destroy_wgpu_video_host", "flight_destroy_wgpu_video_host"),
        (
            "get_wgpu_video_host_capability",
            "flight_get_wgpu_video_host_capability",
        ),
        (
            "is_wgpu_video_host_destroyed",
            "flight_is_wgpu_video_host_destroyed",
        ),
    ],
    lent_carriers: &[(
        "*const flight_sdk::HostVideoCapability",
        "ffi_resolve_wgpu_video_lent_capability",
    )],
    excluded: &[],
    token_names: &[
        "FFI_WGPU_VIDEO_HOST_TOKEN_TAG",
        "FFI_WGPU_VIDEO_CAPABILITY_TOKEN_TAG",
    ],
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const ACCESSORS: &[&str] = &["flight_free_wgpu_video_blob"];

const OFF_SURFACE: &[&str] = &["flight_free_wgpu_video_blob"];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [(
        "get_wgpu_video_host_provider",
        "provider identity is compared inside Rust; C has no provider carrier",
    )]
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
        "host-video-wgpu scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("video_wgpu_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("WGPU video host glue parses");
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
        "WGPU video host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-video-wgpu {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-video-wgpu omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
