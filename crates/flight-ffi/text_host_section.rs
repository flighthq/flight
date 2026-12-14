use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-text",
    feature_env: "CARGO_FEATURE_HOST_TEXT",
    crate_dir: "flight-host-text",
    guard: "FLIGHT_HOST_TEXT",
    handle: "FfiTextHostHandle",
    c_handle: "FlightTextHost",
    lowerings: &[
        ("create_text_host", "flight_create_text_host"),
        (
            "create_text_host_face_options",
            "flight_create_text_host_face_options",
        ),
        (
            "create_text_host_options",
            "flight_create_text_host_options",
        ),
        (
            "discover_system_font_with_text_host",
            "flight_discover_system_font_with_text_host",
        ),
        ("dispose_text_host", "flight_dispose_text_host"),
        (
            "explain_text_host_discover",
            "flight_explain_text_host_discover",
        ),
        ("explain_text_host_load", "flight_explain_text_host_load"),
        (
            "explain_text_host_metrics",
            "flight_explain_text_host_metrics",
        ),
        ("explain_text_host_shape", "flight_explain_text_host_shape"),
        (
            "get_glyph_index_for_code_point_with_text_host",
            "flight_get_glyph_index_for_code_point_with_text_host",
        ),
        (
            "get_glyph_outline_advance_with_text_host",
            "flight_get_glyph_outline_advance_with_text_host",
        ),
        (
            "get_glyph_outline_with_text_host",
            "flight_get_glyph_outline_with_text_host",
        ),
        (
            "get_text_host_font_capabilities",
            "flight_get_text_host_font_capabilities",
        ),
        (
            "get_text_host_shaper_capabilities",
            "flight_get_text_host_shaper_capabilities",
        ),
        ("is_text_host_disposed", "flight_is_text_host_disposed"),
        (
            "load_font_bytes_with_text_host",
            "flight_load_font_bytes_with_text_host",
        ),
    ],
    lent_carriers: LENT_CARRIERS,
    // The text section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostFontLoadingCapability",
        "ffi_resolve_text_lent_loader",
    ),
    (
        "*const flight_sdk::HostTextShaperCapability",
        "ffi_resolve_text_lent_shaper",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_TEXT_HOST_TOKEN_TAG",
    "FFI_TEXT_SHAPER_TOKEN_TAG",
    "FFI_TEXT_LOADER_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings: the owned records' accessors and releases,
// and the text layout context bound to a host's shaper (flight-text's constructor, not a host-text
// export).
const ACCESSORS: &[&str] = &[
    "flight_create_text_layout_context_with_text_host",
    "flight_free_text_host_face_options",
    "flight_free_text_host_operation_explanation",
    "flight_free_text_host_options",
    "flight_get_text_host_face_options_face_index",
    "flight_get_text_host_operation_explanation_message",
    "flight_get_text_host_operation_explanation_reason",
    "flight_get_text_host_options_max_cmap_groups",
    "flight_get_text_host_options_max_cmap_operations",
    "flight_get_text_host_options_max_discovery_files",
    "flight_get_text_host_options_max_faces",
    "flight_get_text_host_options_max_font_bytes",
    "flight_get_text_host_options_max_font_size",
    "flight_get_text_host_options_max_glyph_pixels",
    "flight_get_text_host_options_max_woff_decoded_bytes",
    "flight_get_text_host_options_max_woff_tables",
    "flight_set_text_host_face_options_face_index",
    "flight_set_text_host_options_max_cmap_groups",
    "flight_set_text_host_options_max_cmap_operations",
    "flight_set_text_host_options_max_discovery_files",
    "flight_set_text_host_options_max_faces",
    "flight_set_text_host_options_max_font_bytes",
    "flight_set_text_host_options_max_font_size",
    "flight_set_text_host_options_max_glyph_pixels",
    "flight_set_text_host_options_max_woff_decoded_bytes",
    "flight_set_text_host_options_max_woff_tables",
];

// The releases neither produce nor consume an SDK carrier, so they stay out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &[
    "flight_free_text_host_face_options",
    "flight_free_text_host_operation_explanation",
    "flight_free_text_host_options",
];

const DIRECT_TEXT: &str = "C shapes and measures through flight_shape_text_run, flight_get_font_metrics and the other consumers of the lent shaper, which run the same bounded backend";

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "get_text_host_font_variation_axes",
            "it takes a FontFace and returns a list of axis records, neither of which C holds",
        ),
        (
            "explain_text_host_rasterize",
            "it takes a GlyphRasterizeOptions, which C cannot author, and explains the rasterizer C does not reach",
        ),
        (
            "get_text_host_glyph_capabilities",
            "no C consumer takes the glyph rasterizer",
        ),
        ("measure_font_with_text_host", DIRECT_TEXT),
        (
            "rasterize_glyph_with_text_host",
            "no C consumer takes the glyph rasterizer or its bitmap",
        ),
        ("shape_text_with_text_host", DIRECT_TEXT),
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
        "host-text scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("text_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("text host glue parses");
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
        "text host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-text {c} <- {rust}"))
        .chain(
            export_policies().map(|(name, reason)| format!("host-text omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
