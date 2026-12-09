use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-canvas-wgpu",
    feature_env: "CARGO_FEATURE_HOST_CANVAS_WGPU",
    crate_dir: "flight-host-canvas-wgpu",
    guard: "FLIGHT_HOST_CANVAS_WGPU",
    handle: "FfiWgpuCanvasImageHostHandle",
    c_handle: "FlightWgpuCanvasImageHost",
    lowerings: &[
        (
            "create_wgpu_canvas_image_host",
            "flight_create_wgpu_canvas_image_host",
        ),
        (
            "destroy_wgpu_canvas_image_host",
            "flight_destroy_wgpu_canvas_image_host",
        ),
        (
            "get_wgpu_canvas_image_host_capability",
            "flight_get_wgpu_canvas_image_host_capability",
        ),
        (
            "is_wgpu_canvas_image_host_destroyed",
            "flight_is_wgpu_canvas_image_host_destroyed",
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
    "ffi_resolve_wgpu_canvas_image_lent_capability",
)];

const TOKEN_NAMES: &[&str] = &[
    "FFI_WGPU_CANVAS_IMAGE_HOST_TOKEN_TAG",
    "FFI_WGPU_CANVAS_IMAGE_CAPABILITY_TOKEN_TAG",
];

// The C function the glue emits beyond the lowerings.
const ACCESSORS: &[&str] = &["flight_set_wgpu_render_state_options_canvas_image_host"];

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
        "host-canvas-wgpu scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("canvas_wgpu_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("WGPU canvas image host glue parses");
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
        "WGPU canvas image host section must emit only the named functions",
    );
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-canvas-wgpu {c} <- {rust}"))
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
