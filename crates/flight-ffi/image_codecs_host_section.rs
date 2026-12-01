use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-image-codecs",
    feature_env: "CARGO_FEATURE_HOST_IMAGE_CODECS",
    crate_dir: "flight-host-image-codecs",
    guard: "FLIGHT_HOST_IMAGE_CODECS",
    handle: "FfiImageCodecsHostHandle",
    c_handle: "FlightImageCodecsHost",
    lowerings: &[
        (
            "create_image_codecs_host",
            "flight_create_image_codecs_host",
        ),
        (
            "create_image_codecs_host_options",
            "flight_create_image_codecs_host_options",
        ),
        (
            "destroy_image_codecs_host",
            "flight_destroy_image_codecs_host",
        ),
        (
            "explain_image_codecs_host_decode",
            "flight_explain_image_codecs_host_decode",
        ),
        (
            "explain_image_codecs_host_encode",
            "flight_explain_image_codecs_host_encode",
        ),
        (
            "get_image_codecs_host_decode_capabilities",
            "flight_get_image_codecs_host_decode_capabilities",
        ),
        (
            "get_image_codecs_host_encode_capabilities",
            "flight_get_image_codecs_host_encode_capabilities",
        ),
        (
            "is_image_codecs_host_destroyed",
            "flight_is_image_codecs_host_destroyed",
        ),
    ],
    lent_carriers: LENT_CARRIERS,
    // The image codecs section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostImageDecodeCapabilities",
        "ffi_resolve_image_codecs_lent_decode",
    ),
    (
        "*const flight_sdk::HostImageEncodeCapabilities",
        "ffi_resolve_image_codecs_lent_encode",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_IMAGE_CODECS_HOST_TOKEN_TAG",
    "FFI_IMAGE_CODECS_DECODE_TOKEN_TAG",
    "FFI_IMAGE_CODECS_ENCODE_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings: the owned records' accessors and releases.
const ACCESSORS: &[&str] = &[
    "flight_free_image_codecs_host_operation_explanation",
    "flight_free_image_codecs_host_options",
    "flight_get_image_codecs_host_operation_explanation_message",
    "flight_get_image_codecs_host_operation_explanation_reason",
    "flight_get_image_codecs_host_options_max_encoded_bytes",
    "flight_get_image_codecs_host_options_max_height",
    "flight_get_image_codecs_host_options_max_pixels",
    "flight_get_image_codecs_host_options_max_width",
    "flight_set_image_codecs_host_options_max_encoded_bytes",
    "flight_set_image_codecs_host_options_max_height",
    "flight_set_image_codecs_host_options_max_pixels",
    "flight_set_image_codecs_host_options_max_width",
];

// The releases neither produce nor consume an SDK carrier, so they stay out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &[
    "flight_free_image_codecs_host_operation_explanation",
    "flight_free_image_codecs_host_options",
];

const DIRECT_CODEC: &str = "C decodes and encodes through flight_decode_image and flight_encode_image on the lent capability groups, which run the same bounded backend";

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        ("decode_image_with_image_codecs_host", DIRECT_CODEC),
        ("encode_image_with_image_codecs_host", DIRECT_CODEC),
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
        "host-image-codecs scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("image_codecs_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("image codecs host glue parses");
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
        "image codecs host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-image-codecs {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-image-codecs omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
