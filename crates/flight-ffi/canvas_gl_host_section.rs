use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-canvas-gl",
    feature_env: "CARGO_FEATURE_HOST_CANVAS_GL",
    crate_dir: "flight-host-canvas-gl",
    guard: "FLIGHT_HOST_CANVAS_GL",
    handle: "FfiGlCanvasImageHostHandle",
    c_handle: "FlightGlCanvasImageHost",
    lowerings: &[
        (
            "create_gl_canvas_image_host",
            "flight_create_gl_canvas_image_host",
        ),
        (
            "destroy_gl_canvas_image_host",
            "flight_destroy_gl_canvas_image_host",
        ),
        (
            "get_gl_canvas_image_host_capability",
            "flight_get_gl_canvas_image_host_capability",
        ),
        (
            "is_gl_canvas_image_host_destroyed",
            "flight_is_gl_canvas_image_host_destroyed",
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
    "*const flight_sdk::HostImageCapability",
    "ffi_resolve_gl_canvas_image_lent_capability",
)];

const TOKEN_NAMES: &[&str] = &[
    "FFI_GL_CANVAS_IMAGE_HOST_TOKEN_TAG",
    "FFI_GL_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings.
const ACCESSORS: &[&str] = &[
    "flight_register_standard_gl_canvas_shape_commands",
    "flight_set_gl_render_state_options_canvas_image_host",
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
        "host-canvas-gl scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("canvas_gl_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("GL canvas image host glue parses");
    let surface: Vec<String> = parsed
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
        "GL canvas image host section must emit only the named functions",
    );
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-canvas-gl {c} <- {rust}"))
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
