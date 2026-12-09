use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-shell",
    feature_env: "CARGO_FEATURE_HOST_SHELL",
    crate_dir: "flight-host-shell",
    guard: "FLIGHT_HOST_SHELL",
    handle: "FfiNativeShellHostHandle",
    c_handle: "FlightNativeShellHost",
    lowerings: &[
        (
            "create_native_shell_host",
            "flight_create_native_shell_host",
        ),
        (
            "get_native_shell_host_process_capability",
            "flight_get_native_shell_host_process_capability",
        ),
    ],
    lent_carriers: &[],
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const TOKEN_NAMES: &[&str] = &[
    "FFI_NATIVE_SHELL_HOST_TOKEN_TAG",
    "FFI_NATIVE_SHELL_CAPABILITY_TOKEN_TAG",
    "FFI_NATIVE_SHELL_PROCESS_TOKEN_TAG",
];

const ACCESSORS: &[&str] = &[
    "flight_close_native_shell_process_stdin",
    "flight_destroy_native_shell_host",
    "flight_free_native_shell_process",
    "flight_read_native_shell_process_stderr",
    "flight_read_native_shell_process_stdout",
    "flight_spawn_native_shell_process",
    "flight_terminate_native_shell_process",
    "flight_wait_native_shell_process_exit",
    "flight_write_native_shell_process_stdin",
];

const OFF_SURFACE: &[&str] = &[
    "flight_destroy_native_shell_host",
    "flight_free_native_shell_process",
];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [(
        "get_native_shell_host_capabilities",
        "C takes the process capability token directly; no C consumer takes the shell capability group",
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
        "host-shell scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("shell_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("native shell host glue parses");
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
        "native shell host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-shell {c} <- {rust}"))
        .chain(
            export_policies().map(|(name, reason)| format!("host-shell omitted {name}: {reason}")),
        )
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
