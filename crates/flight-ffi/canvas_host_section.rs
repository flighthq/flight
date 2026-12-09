use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-canvas",
    feature_env: "CARGO_FEATURE_HOST_CANVAS",
    crate_dir: "flight-host-canvas",
    guard: "FLIGHT_HOST_CANVAS",
    handle: "FfiNativeCanvasHostHandle",
    c_handle: "FlightNativeCanvasHost",
    lowerings: &[
        (
            "create_native_canvas_host",
            "flight_create_native_canvas_host",
        ),
        (
            "get_native_canvas_host_capability",
            "flight_get_native_canvas_host_capability",
        ),
        (
            "read_native_canvas_surface_pixels",
            "flight_read_native_canvas_surface_pixels",
        ),
    ],
    lent_carriers: LENT_CARRIERS,
    // The section lowers and checks its exports through its own `generate` and `check_exports`, so
    // the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[(
    "*const flight_sdk::HostCanvasCapability",
    "ffi_resolve_native_canvas_lent_capability",
)];

const TOKEN_NAMES: &[&str] = &[
    "FFI_NATIVE_CANVAS_HOST_TOKEN_TAG",
    "FFI_NATIVE_CANVAS_CAPABILITY_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings.
const ACCESSORS: &[&str] = &[
    "flight_destroy_native_canvas_host",
    "flight_register_standard_wgpu_canvas_shape_commands",
    "flight_set_canvas_render_state_options_canvas_host",
];

// The C functions the text-host glue emits when the host-text feature is also built.
const TEXT_HOST_ACCESSORS: &[&str] = &["flight_create_native_canvas_host_with_text_host"];

// The release neither produces nor consumes an SDK carrier, so it stays out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &["flight_destroy_native_canvas_host"];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "clear_native_canvas_text_shaper_cache",
            "C shapes text through the text host's lent shaper; the canvas-measuring shaper has no C owner",
        ),
        (
            "create_native_canvas_image_host",
            "C decodes images through the native image codec and image hosts; the canvas image host has no C consumer",
        ),
        (
            "create_native_canvas_image_source",
            "no C consumer draws a HostImageSource; C draws images through the scene's textures",
        ),
        (
            "create_native_canvas_text_shaper",
            "C shapes text through the text host's lent shaper; the canvas-measuring shaper has no C owner",
        ),
        (
            "destroy_native_canvas_image_host",
            "the canvas image host is not lowered, so nothing C owns is destroyed",
        ),
        (
            "get_native_canvas_host_capabilities",
            "no C consumer takes the canvas capability group; its one slot is lent by flight_get_native_canvas_host_capability",
        ),
        (
            "get_native_canvas_image_host_bitmap_readback_capability",
            "the canvas image host is not lowered",
        ),
        (
            "get_native_canvas_image_host_capability",
            "the canvas image host is not lowered",
        ),
        (
            "get_native_canvas_image_host_resolver_state",
            "the canvas image host is not lowered",
        ),
        (
            "get_native_canvas_image_source_extent",
            "the backend canvas image hosts read native canvas image sources; C reads surfaces through flight_read_native_canvas_surface_pixels",
        ),
        (
            "get_native_canvas_surface_image_source",
            "no C consumer draws a HostImageSource; flight_read_native_canvas_surface_pixels reads a surface",
        ),
        (
            "get_native_canvas_text_shaper_capabilities",
            "C shapes text through the text host's lent shaper; the canvas-measuring shaper has no C owner",
        ),
        (
            "get_native_canvas_text_shaper_capability",
            "C shapes text through the text host's lent shaper; the canvas-measuring shaper has no C owner",
        ),
        (
            "is_native_canvas_image_host_destroyed",
            "the canvas image host is not lowered",
        ),
        (
            "read_native_canvas_image_source_pixels",
            "the backend canvas image hosts read native canvas image sources; C reads surfaces through flight_read_native_canvas_surface_pixels",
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
        "host-canvas scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("canvas_host_glue.rs").to_string();
    let expected: BTreeSet<_> = FEATURE
        .lowerings
        .iter()
        .map(|(_, c)| *c)
        .chain(ACCESSORS.iter().copied())
        .collect();
    let parsed = syn::parse_file(&output).expect("native canvas host glue parses");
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
    assert_eq!(
        surface.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        expected,
        "native canvas host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-canvas {c} <- {rust}"))
        .chain(
            export_policies().map(|(name, reason)| format!("host-canvas omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}

// Appends the constructor that draws text through a text host's rasterizer, for a build that also
// carries the host-text section.
pub(crate) fn append_text_host_glue(section: &mut HostSection) {
    section.output.push('\n');
    section
        .output
        .push_str(include_str!("canvas_text_host_glue.rs"));
    section
        .surface
        .extend(TEXT_HOST_ACCESSORS.iter().map(|name| name.to_string()));
}
