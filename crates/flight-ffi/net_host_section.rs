use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-net",
    feature_env: "CARGO_FEATURE_HOST_NET",
    crate_dir: "flight-host-net",
    guard: "FLIGHT_HOST_NET",
    handle: "FfiNetHostHandle",
    c_handle: "FlightNetHost",
    lowerings: &[
        ("create_net_host", "flight_create_net_host"),
        (
            "create_net_host_cookie_capability",
            "flight_create_net_host_cookie_capability",
        ),
        (
            "create_net_host_font_url_fetch_capability",
            "flight_create_net_host_font_url_fetch_capability",
        ),
        ("create_net_host_options", "flight_create_net_host_options"),
        (
            "create_net_host_reachability_capability",
            "flight_create_net_host_reachability_capability",
        ),
        (
            "create_net_host_socket_datagram_capability",
            "flight_create_net_host_socket_datagram_capability",
        ),
        (
            "create_net_host_socket_listener_capability",
            "flight_create_net_host_socket_listener_capability",
        ),
        (
            "create_net_host_socket_resolution_capability",
            "flight_create_net_host_socket_resolution_capability",
        ),
        (
            "create_net_host_socket_tcp_capability",
            "flight_create_net_host_socket_tcp_capability",
        ),
        (
            "create_net_host_socket_tls_capability",
            "flight_create_net_host_socket_tls_capability",
        ),
        ("destroy_net_host", "flight_destroy_net_host"),
        (
            "explain_net_host_response",
            "flight_explain_net_host_response",
        ),
        ("get_net_host_capability", "flight_get_net_host_capability"),
        (
            "get_net_host_response_status_text",
            "flight_get_net_host_response_status_text",
        ),
        ("is_net_host_destroyed", "flight_is_net_host_destroyed"),
    ],
    lent_carriers: LENT_CARRIERS,
    // The net section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[(
    "*const flight_sdk::HostNetCapability",
    "ffi_resolve_net_lent_capability",
)];

const TOKEN_NAMES: &[&str] = &["FFI_NET_HOST_TOKEN_TAG", "FFI_NET_CAPABILITY_TOKEN_TAG"];

// The C functions the glue emits beyond the lowerings: the owned records' accessors and releases.
const ACCESSORS: &[&str] = &[
    "flight_free_net_host_cookie_capability",
    "flight_free_net_host_font_url_fetch_capability",
    "flight_free_net_host_options",
    "flight_free_net_host_reachability_capability",
    "flight_free_net_host_response_explanation",
    "flight_free_net_host_socket_datagram_capability",
    "flight_free_net_host_socket_listener_capability",
    "flight_free_net_host_socket_resolution_capability",
    "flight_free_net_host_socket_tcp_capability",
    "flight_free_net_host_socket_tls_capability",
    "flight_get_net_host_options_max_idle_connections",
    "flight_get_net_host_options_redirect_limit",
    "flight_get_net_host_response_explanation_reason",
    "flight_get_net_host_response_explanation_url",
    "flight_set_net_host_options_max_idle_connections",
    "flight_set_net_host_options_redirect_limit",
    "flight_read_tcp_socket",
    "flight_write_tcp_socket",
];

// The releases and setters are not producers or consumers of any SDK carrier, so they stay out of
// the reachability surface.
const OFF_SURFACE: &[&str] = &[
    "flight_free_net_host_cookie_capability",
    "flight_free_net_host_font_url_fetch_capability",
    "flight_free_net_host_options",
    "flight_free_net_host_reachability_capability",
    "flight_free_net_host_response_explanation",
    "flight_free_net_host_socket_datagram_capability",
    "flight_free_net_host_socket_listener_capability",
    "flight_free_net_host_socket_resolution_capability",
    "flight_free_net_host_socket_tcp_capability",
    "flight_free_net_host_socket_tls_capability",
];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return [
        (
            "get_net_host_capabilities",
            "no C consumer takes the net capability group; its one slot is lent by flight_get_net_host_capability",
        ),
        (
            "get_net_host_provider",
            "provider identity is compared inside Rust; C has no provider carrier",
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
        "host-net scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("net_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("net host glue parses");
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
        "net host section must emit only the named functions",
    );
    surface.retain(|name| !OFF_SURFACE.contains(&name.as_str()));
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-net {c} <- {rust}"))
        .chain(export_policies().map(|(name, reason)| format!("host-net omitted {name}: {reason}")))
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
