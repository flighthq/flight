use std::collections::BTreeSet;

use super::{HostFeature, HostSection};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-winit",
    feature_env: "CARGO_FEATURE_HOST_WINIT",
    crate_dir: "flight-host-winit",
    guard: "FLIGHT_HOST_WINIT",
    handle: "FfiWinitHostHandle",
    c_handle: "FlightWinitHost",
    lowerings: &[
        ("create_winit_host", "flight_create_winit_host"),
        (
            "create_winit_host_options",
            "flight_create_winit_host_options",
        ),
        (
            "get_winit_host_native_window",
            "flight_get_winit_host_native_window",
        ),
        (
            "is_winit_host_transparent",
            "flight_is_winit_host_transparent",
        ),
        (
            "get_winit_preferred_locale",
            "flight_get_winit_preferred_locale",
        ),
        (
            "create_winit_host_surface",
            "flight_create_winit_host_surface",
        ),
        ("destroy_winit_host", "flight_destroy_winit_host"),
        (
            "get_winit_host_adapter_backend",
            "flight_get_winit_host_adapter_backend",
        ),
        (
            "get_winit_host_surface_alpha_mode",
            "flight_get_winit_host_surface_alpha_mode",
        ),
        (
            "get_winit_host_adapter_name",
            "flight_get_winit_host_adapter_name",
        ),
        (
            "enable_winit_host_presented_frame_capture",
            "flight_enable_winit_host_presented_frame_capture",
        ),
        (
            "enable_winit_host_screen_copy",
            "flight_enable_winit_host_screen_copy",
        ),
        (
            "get_winit_host_app_loop_capability",
            "flight_get_winit_host_app_loop_capability",
        ),
        (
            "get_winit_host_app_locale_capability",
            "flight_get_winit_host_app_locale_capability",
        ),
        (
            "get_winit_host_message_dialog",
            "flight_get_winit_host_message_dialog",
        ),
        (
            "get_winit_host_app_path_capability",
            "flight_get_winit_host_app_path_capability",
        ),
        (
            "get_winit_host_cursor_backend",
            "flight_set_winit_host_cursor",
        ),
        (
            "get_winit_host_element_fullscreen_capability",
            "flight_get_winit_host_element_fullscreen_capability",
        ),
        (
            "get_winit_host_fullscreen_target",
            "flight_get_winit_host_fullscreen_target",
        ),
        (
            "get_winit_host_input_cursor_position_capability",
            "flight_get_winit_host_input_cursor_position_capability",
        ),
        (
            "get_winit_host_input_drop_file_capability",
            "flight_get_winit_host_input_drop_file_capability",
        ),
        (
            "get_winit_host_input_focus_capability",
            "flight_get_winit_host_input_focus_capability",
        ),
        (
            "get_winit_host_input_ingress_capability",
            "flight_get_winit_host_input_ingress_capability",
        ),
        (
            "get_winit_host_input_pointer_lock_capability",
            "flight_get_winit_host_input_pointer_lock_capability",
        ),
        (
            "get_winit_host_input_source",
            "flight_get_winit_host_input_source",
        ),
        (
            "get_winit_host_input_target",
            "flight_get_winit_host_input_target",
        ),
        (
            "get_winit_host_input_text_input_capability",
            "flight_get_winit_host_input_text_input_capability",
        ),
        (
            "get_winit_host_lifecycle_capability",
            "flight_get_winit_host_lifecycle_capability",
        ),
        (
            "get_winit_host_power_capabilities",
            "flight_get_winit_host_power_capabilities",
        ),
        (
            "get_winit_host_screen_display_mode_capability",
            "flight_get_winit_host_screen_display_mode_capability",
        ),
        (
            "get_winit_host_shell_external_capability",
            "flight_get_winit_host_shell_external_capability",
        ),
        (
            "get_winit_host_wgpu_capability",
            "flight_get_winit_host_wgpu_capability",
        ),
        (
            "get_winit_host_render_target",
            "flight_create_winit_host_render_target",
        ),
        (
            "get_winit_host_wgpu_device",
            "flight_get_winit_host_wgpu_device",
        ),
        (
            "get_winit_host_window_appearance_capability",
            "flight_get_winit_host_window_appearance_capability",
        ),
        (
            "get_winit_host_window_attention_capability",
            "flight_get_winit_host_window_attention_capability",
        ),
        (
            "get_winit_host_window_capabilities",
            "flight_get_winit_host_window_capabilities",
        ),
        (
            "get_winit_host_window_focus_capability",
            "flight_get_winit_host_window_focus_capability",
        ),
        (
            "get_winit_host_window_fullscreen_capability",
            "flight_get_winit_host_window_fullscreen_capability",
        ),
        (
            "get_winit_host_window_geometry_capability",
            "flight_get_winit_host_window_geometry_capability",
        ),
        (
            "get_winit_host_window_lifecycle_capability",
            "flight_get_winit_host_window_lifecycle_capability",
        ),
        (
            "get_winit_host_window_size_constraints_capability",
            "flight_get_winit_host_window_size_constraints_capability",
        ),
        (
            "get_winit_host_window_state_capability",
            "flight_get_winit_host_window_state_capability",
        ),
        (
            "get_winit_host_window_visibility_capability",
            "flight_get_winit_host_window_visibility_capability",
        ),
        (
            "get_winit_host_window_z_order_capability",
            "flight_get_winit_host_window_z_order_capability",
        ),
        (
            "is_winit_host_software_adapter",
            "flight_is_winit_host_software_adapter",
        ),
        ("pump_winit_host", "flight_pump_winit_host"),
        ("pump_winit_host_timeout", "flight_pump_winit_host_timeout"),
        (
            "read_winit_host_presented_frame",
            "flight_read_winit_host_presented_frame",
        ),
        ("run_winit_host", "flight_run_winit_host"),
    ],
    lent_carriers: LENT_CARRIERS,
    // The winit section lowers and checks its exports through its own `generate` and
    // `check_exports`, so the generic exclusions, support and wrappers stay empty.
    excluded: &[],
    token_names: TOKEN_NAMES,
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostAppLoopCapability",
        "ffi_resolve_winit_lent_app_loop",
    ),
    (
        "*const flight_sdk::HostAppLocaleCapability",
        "ffi_resolve_winit_lent_app_locale",
    ),
    (
        "*const flight_sdk::HostMessageDialogCapability",
        "ffi_resolve_winit_lent_message_dialog",
    ),
    (
        "*const flight_sdk::HostAppPathCapability",
        "ffi_resolve_winit_lent_app_path",
    ),
    (
        "*const flight_sdk::HostElementFullscreenCapability",
        "ffi_resolve_winit_lent_element_fullscreen",
    ),
    (
        "*const flight_sdk::HostInputIngressCapability",
        "ffi_resolve_winit_lent_input",
    ),
    (
        "*const flight_sdk::HostInputDropFileCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputCursorPositionCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputFocusCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputPointerLockCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputTextInputCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostScreenDisplayModeCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostLifecycleCapability",
        "ffi_resolve_winit_lent_lifecycle",
    ),
    (
        "*const flight_sdk::HostPowerKeepAwakeCapability",
        "ffi_resolve_winit_lent_keep_awake",
    ),
    (
        "*const flight_sdk::HostShellExternalCapability",
        "ffi_resolve_winit_lent_shell_external",
    ),
    (
        "*const flight_sdk::HostWgpuCapability",
        "ffi_resolve_winit_lent_capability",
    ),
    (
        "*const flight_sdk::HostWindowAppearanceCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowAttentionCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowCapabilities",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowFocusCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowFullscreenCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowGeometryCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowLifecycleCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowSizeConstraintsCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowStateCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowVisibilityCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowZOrderCapability",
        "ffi_resolve_winit_window_carrier",
    ),
    (
        "*const flight_sdk::InputIngressSource",
        "ffi_resolve_winit_lent_input_source",
    ),
    (
        "*const flight_sdk::SurfaceRef",
        "ffi_resolve_winit_lent_surface",
    ),
    (
        "*const flight_sdk::WgpuDevice",
        "ffi_resolve_winit_lent_device",
    ),
    (
        "*const flight_sdk::WgpuRenderTarget",
        "ffi_resolve_winit_lent_render_target",
    ),
];

const TOKEN_NAMES: &[&str] = &[
    "FFI_WINIT_APP_LOCALE_TOKEN_TAG",
    "FFI_WINIT_APP_LOOP_TOKEN_TAG",
    "FFI_WINIT_DEVICE_TOKEN_TAG",
    "FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG",
    "FFI_WINIT_HOST_TOKEN_TAG",
    "FFI_WINIT_INPUT_SOURCE_TOKEN_TAG",
    "FFI_WINIT_INPUT_TOKEN_TAG",
    "FFI_WINIT_LIFECYCLE_TOKEN_TAG",
    "FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG",
    "FFI_WINIT_POWER_TOKEN_TAG",
    "FFI_WINIT_RENDER_TARGET_TOKEN_TAG",
    "FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG",
    "FFI_WINIT_SURFACE_TOKEN_TAG",
    "FFI_WINIT_WGPU_TOKEN_TAG",
];

const TRANSLATION: &[&str] = &[
    "build_winit_ime_text_data",
    "build_winit_keyboard_data",
    "build_winit_pointer_data",
    "build_winit_text_data",
    "build_winit_touch_data",
    "build_winit_wheel_data",
    "dispatch_winit_text",
    "get_winit_key_event_modifiers",
    "is_winit_committed_key_text",
    "is_winit_press",
    "translate_winit_key",
    "translate_winit_key_code",
    "translate_winit_key_location",
    "translate_winit_mouse_button",
    "translate_winit_named_key",
    "translate_winit_physical_key",
    "translate_winit_scroll_delta",
    "update_winit_pointer_buttons",
];

const WINDOW_CONTROLS: &[&str] = &[
    "get_winit_host_screen_capabilities",
    "get_winit_host_screen_query_capability",
    "get_winit_host_surface_capabilities",
    "get_winit_host_surface_display_capability",
    "get_winit_host_surface_resize_capability",
];

fn export_policies() -> impl Iterator<Item = (&'static str, &'static str)> {
    return TRANSLATION
        .iter()
        .map(|name| (*name, "native event translation stays under the host pump"))
        .chain(WINDOW_CONTROLS.iter().map(|name| {
            (
                *name,
                "window controls are outside the C pump/render surface",
            )
        }))
        .chain([
            (
                "run_android_activity",
                "NativeActivity passes a Rust AndroidApp and frame closure. C callers lend an ANativeWindow through flight_create_caller_wgpu_context and flight_rebind_caller_wgpu_surface",
            ),
            (
                "get_winit_host_display_handle",
                super::NATIVE_WINDOW_RAW_HANDLES,
            ),
            (
                "get_winit_host_window_handle",
                super::NATIVE_WINDOW_RAW_HANDLES,
            ),
            (
                "create_winit_event_loop",
                "C shares one winit event loop through its native loop owner and window constructors",
            ),
            (
                "create_winit_event_loop_host",
                "C shares one winit event loop through its native loop owner and window constructors",
            ),
            (
                "destroy_winit_event_loop",
                "C shares one winit event loop through its native loop owner and window constructors",
            ),
            (
                "create_winit_window_options",
                "the native window constructor supplies title and size as individual arguments",
            ),
            (
                "request_winit_host_exit",
                "the common flight_request_native_window_exit dispatches to the winit host",
            ),
            (
                "get_winit_host_input_capabilities",
                "its drop-file, focus, pointer-lock and ingress leaves are lent one by one",
            ),
            (
                "explain_winit_host_failure",
                "typed Rust errors are not passed through this section",
            ),
            (
                "explain_winit_pump_status",
                "the C pump returns a documented status and exit code",
            ),
        ]);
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
        "host-winit scan changed: unaccounted {added:?}, missing {removed:?}"
    ));
}

pub(crate) fn generate() -> HostSection {
    let output = include_str!("winit_host_glue.rs").to_string();
    let parsed = syn::parse_file(&output).expect("winit host glue parses");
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
        .chain([
            "flight_create_winit_native_event_loop",
            "flight_free_winit_host_options",
            "flight_set_winit_host_options_render_backend",
            "flight_create_winit_native_window_from_options",
            "flight_create_winit_host_from_options",
            "flight_request_winit_host_offscreen_device",
            "flight_create_winit_native_window",
            "flight_free_winit_host",
            "flight_get_winit_host_power_keep_awake_capability",
            "flight_get_winit_host_preferred_locale",
            "flight_get_winit_preferred_locale",
            "flight_request_winit_host_pointer_lock",
            "flight_poll_winit_host_pointer_lock",
            "flight_is_winit_host_pointer_lock_pending",
            "flight_create_winit_native_window_with_transparency",
            "flight_create_winit_host_with_transparency",
            "flight_set_winit_host_display_keep_awake",
        ])
        .collect();
    assert_eq!(
        surface.iter().map(String::as_str).collect::<BTreeSet<_>>(),
        expected,
        "winit host section must emit only the named functions",
    );
    surface.retain(|name| name != "flight_free_winit_host");
    let report = FEATURE
        .lowerings
        .iter()
        .map(|(rust, c)| format!("host-winit {c} <- {rust}"))
        .chain(
            export_policies().map(|(name, reason)| format!("host-winit omitted {name}: {reason}")),
        )
        .chain([
            "host-winit flight_get_winit_host_power_keep_awake_capability lends the optional keep_awake slot"
                .to_string(),
            "host-winit flight_set_winit_host_display_keep_awake applies the creator-thread capability"
                .to_string(),
        ])
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}
