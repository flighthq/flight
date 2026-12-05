use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-image-wgpu",
    feature_env: "CARGO_FEATURE_HOST_IMAGE_WGPU",
    crate_dir: "flight-host-image-wgpu",
    guard: "FLIGHT_HOST_IMAGE_WGPU",
    handle: "FfiWgpuImageHostHandle",
    c_handle: "FlightWgpuImageHost",
    lowerings: &[
        ("create_wgpu_image_host", "flight_create_wgpu_image_host"),
        ("destroy_wgpu_image_host", "flight_destroy_wgpu_image_host"),
        (
            "get_wgpu_image_host_capability",
            "flight_get_wgpu_image_host_capability",
        ),
        (
            "get_wgpu_image_host_bitmap_readback_capability",
            "flight_get_wgpu_image_host_bitmap_readback_capability",
        ),
        (
            "get_wgpu_image_host_resolver_state",
            "flight_get_wgpu_image_host_resolver_state",
        ),
        (
            "get_wgpu_image_host_source",
            "flight_get_wgpu_image_host_source",
        ),
        (
            "is_wgpu_image_host_destroyed",
            "flight_is_wgpu_image_host_destroyed",
        ),
    ],
    lent_carriers: LENT_CARRIERS,
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostImageCapability",
        "ffi_resolve_wgpu_image_lent_capability",
    ),
    (
        "*const flight_sdk::ImageResolverState",
        "ffi_resolve_wgpu_image_lent_resolver",
    ),
    (
        "*const flight_sdk::HostBitmapReadbackCapability",
        "ffi_resolve_wgpu_image_lent_readback",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_WGPU_IMAGE_HOST_TOKEN_TAG",
    "FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG",
    "FFI_WGPU_IMAGE_READBACK_TOKEN_TAG",
    "FFI_WGPU_IMAGE_RESOLVER_TOKEN_TAG",
];

const ACCESSORS: &[&str] = &["flight_free_wgpu_image_host_source"];

const OFF_SURFACE: &[&str] = &["flight_free_wgpu_image_host_source"];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [(
        "get_wgpu_image_host_provider",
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
        "host-image-wgpu scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("image_wgpu_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("WGPU image host glue parses");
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
        "WGPU image host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-image-wgpu {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-image-wgpu omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
