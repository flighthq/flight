use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-platform-native",
    feature_env: "CARGO_FEATURE_HOST_PLATFORM_NATIVE",
    crate_dir: "flight-host-platform-native",
    guard: "FLIGHT_HOST_PLATFORM_NATIVE",
    handle: "FfiNativePlatformHostHandle",
    c_handle: "FlightNativePlatformHost",
    lowerings: &[
        (
            "create_native_platform_host",
            "flight_create_native_platform_host",
        ),
        (
            "get_native_platform_host_capability",
            "flight_get_native_platform_host_capability",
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
    "*const flight_sdk::HostPlatformCapability",
    "ffi_resolve_native_platform_lent_capability",
)];

const TOKEN_NAMES: &[&str] = &[
    "FFI_NATIVE_PLATFORM_HOST_TOKEN_TAG",
    "FFI_NATIVE_PLATFORM_CAPABILITY_TOKEN_TAG",
];

// The C functions the glue emits beyond the lowerings.
const ACCESSORS: &[&str] = &["flight_destroy_native_platform_host"];

// The release neither produces nor consumes an SDK carrier, so it stays out of the reachability
// surface.
const OFF_SURFACE: &[&str] = &["flight_destroy_native_platform_host"];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "create_native_app_path_capability",
            "provider factory for desktop hosts. C borrows the constructed capability through flight_get_sdl_host_app_path_capability or flight_get_winit_host_app_path_capability",
        ),
        (
            "get_native_platform_host_capabilities",
            "no C consumer takes the platform capability group; its one slot is lent by flight_get_native_platform_host_capability",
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
        "host-platform-native scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("platform_native_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("native platform host glue parses");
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
        "native platform host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-platform-native {c} <- {rust}"))
        .chain(
            export_policies()
                .map(|(name, reason)| format!("host-platform-native omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
