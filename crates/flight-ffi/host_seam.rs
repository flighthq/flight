// The native host seam: a feature-gated section of the C surface through which a native host crate
// hands C its carriers. A host is an opaque owned handle (a checked direct owner or compatibility
// registry token); the SDK carriers it produces are borrowed pointers into storage the live host
// owns, so the SDK functions that consume those carriers become reachable while nothing is
// constructed from C.
//
// A host feature is scanned exactly: every public function of its crate is lowered here, and the
// build fails when the crate gains or loses one. Its wrappers carry a section tag, and the header
// and HashLink shim wrap that section in the feature's guard macro, so one header serves every
// feature combination and a consumer opts into the declarations its library was built with.

#[path = "audio_codecs_host_section.rs"]
mod audio_codecs_host_section;
#[path = "audiotoolbox_host_section.rs"]
mod audiotoolbox_host_section;
#[path = "canvas_gl_host_section.rs"]
mod canvas_gl_host_section;
#[path = "canvas_host_section.rs"]
mod canvas_host_section;
#[path = "canvas_wgpu_host_section.rs"]
mod canvas_wgpu_host_section;
#[path = "gstreamer_host_section.rs"]
mod gstreamer_host_section;
#[path = "image_codecs_host_section.rs"]
mod image_codecs_host_section;
#[path = "image_wgpu_host_section.rs"]
mod image_wgpu_host_section;
#[path = "ipc_unix_host_section.rs"]
mod ipc_unix_host_section;
#[path = "media_foundation_host_section.rs"]
mod media_foundation_host_section;
#[path = "mediacodec_host_section.rs"]
mod mediacodec_host_section;
#[path = "net_host_section.rs"]
mod net_host_section;
#[path = "openal_host_section.rs"]
mod openal_host_section;
#[path = "platform_native_host_section.rs"]
mod platform_native_host_section;
#[path = "sdl_services_section.rs"]
mod sdl_services_section;
#[path = "shell_host_section.rs"]
mod shell_host_section;
#[path = "text_host_section.rs"]
mod text_host_section;
#[path = "video_gl_host_section.rs"]
mod video_gl_host_section;
#[path = "video_wgpu_host_section.rs"]
mod video_wgpu_host_section;
#[path = "videotoolbox_host_section.rs"]
mod videotoolbox_host_section;
#[path = "winit_host_section.rs"]
mod winit_host_section;

/// A cargo feature of flight-ffi that links and scans one native host crate.
pub struct HostFeature {
    /// The flight-ffi cargo feature, as Cargo names it to build scripts.
    pub feature: &'static str,
    /// The environment variable Cargo sets for a build script when the feature is enabled.
    pub feature_env: &'static str,
    /// The host crate's directory under `crates/`.
    pub crate_dir: &'static str,
    /// The C preprocessor macro that guards the feature's header section.
    pub guard: &'static str,
    /// The Rust type the opaque host handle points to, and its C name.
    pub handle: &'static str,
    pub c_handle: &'static str,
    /// Every public function of the host crate and the C function that lowers it.
    pub lowerings: &'static [(&'static str, &'static str)],
    /// The carrier types this host lends and their registry resolvers.
    pub lent_carriers: &'static [(&'static str, &'static str)],
    /// Public functions of the host crate that have no meaning across the C ABI, each with its
    /// reason. Every public function is either lowered or named here.
    pub excluded: &'static [(&'static str, &'static str)],
    /// The registry tag constants this host section uses.
    pub token_names: &'static [&'static str],
    /// The section's support code, emitted once ahead of its wrappers.
    pub support: &'static str,
    /// The section's wrappers, in emission order.
    pub wrappers: &'static [HostWrapper],
    /// Rewrites the generated SDK wrappers that consume this host's own token carriers, returning
    /// the rewritten source and the rewritten wrappers' names. `None` when its carriers are all
    /// lent carriers, which `guard_lent_carrier_consumers` resolves for every host at once.
    pub guard_consumers: Option<fn(&str) -> (String, Vec<String>)>,
}

/// The section tag a host wrapper carries: `flight-ffi section|<guard>`.
pub const SECTION_DOC_PREFIX: &str = "flight-ffi section|";

pub const HOST_FEATURES: &[HostFeature] = &[
    audio_codecs_host_section::FEATURE,
    audiotoolbox_host_section::FEATURE,
    CALLER_WGPU_FEATURE,
    canvas_gl_host_section::FEATURE,
    canvas_host_section::FEATURE,
    canvas_wgpu_host_section::FEATURE,
    GL_FEATURE,
    gstreamer_host_section::FEATURE,
    HEADLESS_FEATURE,
    NATIVE_LOOP_FEATURE,
    image_codecs_host_section::FEATURE,
    image_wgpu_host_section::FEATURE,
    ipc_unix_host_section::FEATURE,
    media_foundation_host_section::FEATURE,
    mediacodec_host_section::FEATURE,
    net_host_section::FEATURE,
    openal_host_section::FEATURE,
    platform_native_host_section::FEATURE,
    shell_host_section::FEATURE,
    SDL_FEATURE,
    sdl_services_section::FEATURE,
    text_host_section::FEATURE,
    video_gl_host_section::FEATURE,
    video_wgpu_host_section::FEATURE,
    videotoolbox_host_section::FEATURE,
    winit_host_section::FEATURE,
];

const NATIVE_LOOP_FEATURE: HostFeature = HostFeature {
    feature: "native-loop",
    feature_env: "CARGO_FEATURE_NATIVE_LOOP",
    crate_dir: "flight-ffi",
    guard: "FLIGHT_NATIVE_LOOP",
    handle: "FfiNativeEventLoopHandle",
    c_handle: "FlightNativeEventLoop",
    lowerings: &[],
    lent_carriers: &[
        (
            "*const flight_sdk::HostAppLoopCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostInputIngressCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::InputIngressSource",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostWgpuCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::WgpuDevice",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::SurfaceRef",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostSurfaceResizeCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostSurfaceDisplayCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostWindowAttachCapability",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::HostWindowCapabilities",
            "ffi_resolve_native_window_carrier",
        ),
        (
            "*const flight_sdk::NativeWindowHandle",
            "ffi_resolve_native_window_carrier",
        ),
    ],
    excluded: &[],
    token_names: &[
        "FFI_NATIVE_EVENT_LOOP_TOKEN_TAG",
        "FFI_NATIVE_WINDOW_TOKEN_TAG",
        "FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG",
    ],
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const NATIVE_LOOP_SURFACE: &[&str] = &[
    "flight_get_native_window_descriptor",
    "flight_is_native_window_transparent",
    "flight_supports_native_window_feature",
    "flight_explain_native_window_feature",
    "flight_get_native_window_metrics",
    "flight_begin_native_window_drag",
    "flight_set_native_window_pixel_cursor",
    "flight_set_native_window_not_allowed_cursor",
    "flight_get_native_window_theme",
    "flight_set_native_window_theme_listener",
    "flight_set_native_window_drop_listener",
    "flight_stack_native_window",
    "flight_set_native_window_keyboard_grab",
    "flight_set_native_window_pointer_rectangle",
    "flight_set_native_window_fullscreen",
    "flight_get_native_window_fullscreen",
    "flight_create_native_window_wake",
    "flight_wake_native_event_loop",
    "flight_free_native_wake",
    "flight_pump_native_event_loop_timeout",
    "flight_wait_native_event_loop",
    "flight_pump_native_event_loop",
    "flight_request_native_event_loop_exit",
    "flight_request_native_window_exit",
    "flight_destroy_native_window",
    "flight_free_native_window",
    "flight_is_native_window_open",
    "flight_destroy_native_event_loop",
    "flight_free_native_event_loop",
    "flight_get_native_window_app_loop_capability",
    "flight_get_native_window_input_ingress_capability",
    "flight_get_native_window_input_source",
    "flight_request_native_window_pointer_lock",
    "flight_poll_native_window_pointer_lock",
    "flight_get_native_window_creation_failure_stage",
    "flight_get_native_window_creation_failure_platform_message",
    "flight_is_native_window_pointer_lock_pending",
    "flight_get_native_window_gl_capability",
    "flight_get_native_window_wgpu_capability",
    "flight_get_native_window_wgpu_device",
    "flight_get_native_window_surface",
    "flight_get_native_window_surface_resize_capability",
    "flight_get_native_window_surface_display_capability",
    "flight_get_native_window_attach_capability",
    "flight_get_native_window_capabilities",
    "flight_get_native_window_handle",
];

const CALLER_WGPU_FEATURE: HostFeature = HostFeature {
    feature: "caller-wgpu",
    feature_env: "CARGO_FEATURE_CALLER_WGPU",
    crate_dir: "flight-render-wgpu",
    guard: "FLIGHT_CALLER_WGPU",
    handle: "FfiCallerWgpuContextHandle",
    c_handle: "FlightCallerWgpuContext",
    lowerings: &[],
    lent_carriers: &[
        (
            "*const flight_sdk::HostWgpuCapability",
            "ffi_resolve_caller_wgpu_capability",
        ),
        (
            "*const flight_sdk::WgpuDevice",
            "ffi_resolve_caller_wgpu_device",
        ),
        (
            "*const flight_sdk::SurfaceRef",
            "ffi_resolve_caller_wgpu_surface",
        ),
        (
            "*const flight_sdk::HostSurfaceResizeCapability",
            "ffi_resolve_caller_wgpu_resize",
        ),
    ],
    excluded: &[],
    token_names: &[
        "FFI_CALLER_WGPU_CONTEXT_TOKEN_TAG",
        "FFI_CALLER_WGPU_DEVICE_TOKEN_TAG",
        "FFI_CALLER_WGPU_CAPABILITY_TOKEN_TAG",
        "FFI_CALLER_WGPU_SURFACE_TOKEN_TAG",
        "FFI_CALLER_WGPU_RESIZE_TOKEN_TAG",
    ],
    support: "",
    wrappers: &[],
    guard_consumers: None,
};

const CALLER_WGPU_SURFACE: &[&str] = &[
    "flight_create_caller_wgpu_context",
    "flight_create_caller_wgpu_render_target",
    "flight_destroy_caller_wgpu_context",
    "flight_free_caller_wgpu_context",
    "flight_poll_caller_wgpu_context",
    "flight_rebind_caller_wgpu_surface",
    "flight_suspend_caller_wgpu_surface",
    "flight_get_caller_wgpu_capability",
    "flight_get_caller_wgpu_device",
    "flight_get_caller_wgpu_surface",
    "flight_get_caller_wgpu_surface_resize_capability",
];

const GL_FEATURE: HostFeature = HostFeature {
    feature: "gl",
    feature_env: "CARGO_FEATURE_GL",
    crate_dir: "flight-render-gl",
    guard: "FLIGHT_GL",
    handle: "FfiGlContextHandle",
    c_handle: "FlightGlContext",
    lowerings: &[],
    lent_carriers: &[],
    excluded: &[],
    token_names: &[
        "FFI_CALLER_GL_CONTEXT_TOKEN_TAG",
        "FFI_CALLER_GL_OBJECT_TOKEN_TAG",
        "FFI_SDL_GL_HOST_TOKEN_TAG",
        "FFI_SDL_GL_RENDER_STATE_TOKEN_TAG",
        "FFI_SDL_GL_TEXTURE_RENDER_TARGET_TOKEN_TAG",
        "FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG",
        "FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG",
        "FFI_SDL_GL_RENDER_PASS_TOKEN_TAG",
        "FFI_SDL_GL_SCENE_2D_RENDER_PROXIES_TOKEN_TAG",
        "FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG",
        "FFI_SDL_GL_EFFECT_STATE_TOKEN_TAG",
        "FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG",
        "FFI_SDL_GL_SHAPE_RENDERER_DATA_TOKEN_TAG",
        "FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_BUFFER_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_SHADER_PROGRAM_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_SAMPLER_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_TEXTURE_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_TEXTURE_VIEW_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_DESCRIPTOR_TOKEN_TAG",
        "FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG",
    ],
    support: SDL_GL_SUPPORT_TEMPLATE,
    wrappers: SDL_GL_WRAPPERS,
    guard_consumers: Some(guard_sdl_gl_token_carriers),
};

const HEADLESS_FEATURE: HostFeature = HostFeature {
    feature: "host-headless",
    feature_env: "CARGO_FEATURE_HOST_HEADLESS",
    crate_dir: "flight-host-headless",
    guard: "FLIGHT_HOST_HEADLESS",
    handle: "FfiHeadlessHostHandle",
    c_handle: "FlightHeadlessHost",
    lowerings: &[
        (
            "create_bitmap_from_headless_screen_render_target",
            "flight_create_bitmap_from_headless_screen_render_target",
        ),
        ("create_headless_host", "flight_create_headless_host"),
        (
            "create_headless_host_options",
            "flight_create_headless_host_options",
        ),
        (
            "create_headless_host_render_target",
            "flight_create_headless_host_render_target",
        ),
        (
            "create_headless_host_surface",
            "flight_create_headless_host_surface",
        ),
        ("destroy_headless_host", "flight_destroy_headless_host"),
        ("explain_headless_host", "flight_explain_headless_host"),
        (
            "explain_headless_screen_render_target_read_back",
            "flight_explain_headless_screen_render_target_read_back",
        ),
        (
            "get_headless_host_adapter_backend",
            "flight_get_headless_host_adapter_backend",
        ),
        (
            "get_headless_host_adapter_name",
            "flight_get_headless_host_adapter_name",
        ),
        (
            "get_headless_host_wgpu_capability",
            "flight_get_headless_host_wgpu_capability",
        ),
        (
            "get_headless_host_wgpu_device",
            "flight_get_headless_host_wgpu_device",
        ),
        (
            "is_headless_host_destroyed",
            "flight_is_headless_host_destroyed",
        ),
        (
            "is_headless_host_software_adapter",
            "flight_is_headless_host_software_adapter",
        ),
    ],
    lent_carriers: HEADLESS_LENT_CARRIERS,
    excluded: &[],
    token_names: &[
        "FFI_HEADLESS_HOST_TOKEN_TAG",
        "FFI_HEADLESS_DEVICE_TOKEN_TAG",
        "FFI_HEADLESS_CAPABILITY_TOKEN_TAG",
        "FFI_HEADLESS_SURFACE_TOKEN_TAG",
        "FFI_HEADLESS_RENDER_TARGET_TOKEN_TAG",
    ],
    support: HEADLESS_SUPPORT_TEMPLATE,
    wrappers: HEADLESS_WRAPPERS,
    guard_consumers: None,
};

const SDL_FEATURE: HostFeature = HostFeature {
    feature: "host-sdl",
    feature_env: "CARGO_FEATURE_HOST_SDL",
    crate_dir: "flight-host-sdl",
    guard: "FLIGHT_HOST_SDL",
    handle: "FfiSdlGlHostHandle",
    c_handle: "FlightGlContext",
    lowerings: &[
        ("create_default_sdl_host_options", "flight_create_sdl_host"),
        (
            "create_sdl_gl_window_options",
            "flight_create_sdl_host_options",
        ),
        ("create_sdl_host", "flight_create_sdl_host"),
        ("get_sdl_user_folder", "flight_get_sdl_user_folder"),
        (
            "get_sdl_preferred_locale",
            "flight_get_sdl_preferred_locale",
        ),
        // The C host handle is the SDL GL context owner: creation brings it up and destruction
        // tears it down through these.
        ("create_sdl_host_gl_context", "flight_create_sdl_host"),
        ("create_sdl_host_options", "flight_create_sdl_host_options"),
        ("is_sdl_host_transparent", "flight_is_sdl_host_transparent"),
        ("destroy_sdl_host", "flight_destroy_sdl_host"),
        ("destroy_sdl_host_gl_context", "flight_destroy_sdl_host"),
        (
            "explain_sdl_host_failure",
            "flight_explain_sdl_host_failure",
        ),
        (
            "explain_sdl_host_gl_reset_detection",
            "flight_explain_sdl_host_gl_reset_detection",
        ),
        ("explain_sdl_pump_status", "flight_explain_sdl_pump_status"),
        (
            "is_sdl_host_gl_context_current",
            "flight_is_sdl_host_gl_context_current",
        ),
        (
            "make_sdl_host_gl_context_current",
            "flight_make_sdl_host_gl_context_current",
        ),
        ("present_sdl_host_gl", "flight_present_sdl_host_gl"),
        ("pump_sdl_host", "flight_pump_sdl_host"),
        ("pump_sdl_host_timeout", "flight_pump_sdl_host_timeout"),
        (
            "force_sdl_host_gl_context_loss",
            "flight_force_sdl_host_gl_context_loss",
        ),
        (
            "restore_sdl_host_gl_context",
            "flight_restore_sdl_host_gl_context",
        ),
        (
            "get_sdl_host_app_loop_capability",
            "flight_get_sdl_host_app_loop_capability",
        ),
        (
            "get_sdl_host_app_locale_capability",
            "flight_get_sdl_host_app_locale_capability",
        ),
        (
            "get_sdl_host_app_path_capability",
            "flight_get_sdl_host_app_path_capability",
        ),
        (
            "get_sdl_host_power_capabilities",
            "flight_get_sdl_host_power_capabilities",
        ),
        (
            "get_sdl_host_power_keep_awake_capability",
            "flight_get_sdl_host_power_keep_awake_capability",
        ),
        (
            "get_sdl_host_screen_display_mode_capability",
            "flight_get_sdl_host_screen_display_mode_capability",
        ),
        (
            "get_sdl_host_screen_query_capability",
            "flight_get_sdl_host_screen_query_capability",
        ),
        ("get_sdl_host_cursor_backend", "flight_set_sdl_host_cursor"),
        (
            "get_sdl_host_canvas_capability",
            "flight_get_sdl_host_canvas_capability",
        ),
        (
            "get_sdl_host_input_drop_file_capability",
            "flight_get_sdl_host_input_drop_file_capability",
        ),
        (
            "get_sdl_host_input_focus_capability",
            "flight_get_sdl_host_input_focus_capability",
        ),
        (
            "get_sdl_host_gamepad_rumble_capability",
            "flight_get_sdl_host_gamepad_rumble_capability",
        ),
        (
            "get_sdl_host_input_ingress_capability",
            "flight_get_sdl_host_input_ingress_capability",
        ),
        (
            "get_sdl_host_input_cursor_position_capability",
            "flight_get_sdl_host_input_cursor_position_capability",
        ),
        (
            "get_sdl_host_element_fullscreen_capability",
            "flight_get_sdl_host_element_fullscreen_capability",
        ),
        (
            "get_sdl_host_fullscreen_target",
            "flight_get_sdl_host_fullscreen_target",
        ),
        (
            "get_sdl_host_input_pointer_lock_capability",
            "flight_get_sdl_host_input_pointer_lock_capability",
        ),
        (
            "get_sdl_host_pointer_lock_target",
            "flight_get_sdl_host_pointer_lock_target",
        ),
        (
            "get_sdl_host_window_resize_target",
            "flight_get_sdl_host_window_resize_target",
        ),
        (
            "get_sdl_host_input_source",
            "flight_get_sdl_host_input_source",
        ),
        (
            "get_sdl_host_input_text_input_capability",
            "flight_get_sdl_host_input_text_input_capability",
        ),
        (
            "get_sdl_host_native_window",
            "flight_get_sdl_host_native_window",
        ),
        (
            "get_sdl_host_window_attach_capability",
            "flight_get_sdl_host_window_attach_capability",
        ),
        (
            "get_sdl_host_window_attention_capability",
            "flight_get_sdl_host_window_attention_capability",
        ),
        (
            "get_sdl_host_lifecycle_capability",
            "flight_get_sdl_host_lifecycle_capability",
        ),
        (
            "get_sdl_host_shell_external_capability",
            "flight_get_sdl_host_shell_external_capability",
        ),
        (
            "get_sdl_host_gl_capability",
            "flight_get_sdl_host_gl_capability",
        ),
        (
            "get_sdl_host_wgpu_capability",
            "flight_get_sdl_host_wgpu_capability",
        ),
        (
            "get_sdl_host_render_target",
            "flight_create_sdl_host_render_target",
        ),
        (
            "get_sdl_host_wgpu_device",
            "flight_get_sdl_host_wgpu_device",
        ),
        (
            "get_sdl_host_window_appearance_capability",
            "flight_get_sdl_host_window_appearance_capability",
        ),
        (
            "get_sdl_host_window_focus_capability",
            "flight_get_sdl_host_window_focus_capability",
        ),
        (
            "get_sdl_host_window_fullscreen_capability",
            "flight_get_sdl_host_window_fullscreen_capability",
        ),
        (
            "get_sdl_host_window_geometry_capability",
            "flight_get_sdl_host_window_geometry_capability",
        ),
        (
            "get_sdl_host_window_lifecycle_capability",
            "flight_get_sdl_host_window_lifecycle_capability",
        ),
        (
            "get_sdl_host_window_size_constraints_capability",
            "flight_get_sdl_host_window_size_constraints_capability",
        ),
        (
            "get_sdl_host_window_state_capability",
            "flight_get_sdl_host_window_state_capability",
        ),
        (
            "get_sdl_host_window_visibility_capability",
            "flight_get_sdl_host_window_visibility_capability",
        ),
        (
            "get_sdl_host_window_z_order_capability",
            "flight_get_sdl_host_window_z_order_capability",
        ),
        (
            "get_sdl_host_window_capabilities",
            "flight_get_sdl_host_window_capabilities",
        ),
        ("run_sdl_host", "flight_run_sdl_host"),
        ("run_sdl_host_with_access", "flight_run_sdl_host"),
        ("create_sdl_host_surface", "flight_create_sdl_host_surface"),
    ],
    // SDL GL objects use their existing token guards. Common window records use direct carriers.
    lent_carriers: SDL_WINDOW_LENT_CARRIERS,
    excluded: SDL_HOST_EXCLUDED,
    token_names: &[
        "FFI_SDL_WGPU_LEGACY_TOKEN_TAG",
        "FFI_SDL_GL_LEGACY_TOKEN_TAG",
        "FFI_SDL_RUMBLE_TOKEN_TAG",
    ],
    support: "",
    wrappers: SDL_GL_WRAPPERS,
    guard_consumers: None,
};

const SDL_WINDOW_LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostAppLoopCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostAppLocaleCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostAppPathCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostPowerCapabilities",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostPowerKeepAwakeCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostScreenDisplayModeCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostScreenQueryCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostCanvasCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputDropFileCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputFocusCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputGamepadRumbleCapability",
        "ffi_resolve_sdl_window_rumble",
    ),
    (
        "*const flight_sdk::HostInputIngressCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputCursorPositionCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputTextInputCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::InputIngressSource",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostElementFullscreenCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostInputPointerLockCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowAttachCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::NativeWindowHandle",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostLifecycleCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostShellExternalCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostGlCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWgpuCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::WgpuDevice",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::SurfaceRef",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::WgpuRenderTarget",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowAppearanceCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowAttentionCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowFocusCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowFullscreenCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowGeometryCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowLifecycleCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowSizeConstraintsCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowStateCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowVisibilityCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowZOrderCapability",
        "ffi_resolve_sdl_window_carrier",
    ),
    (
        "*const flight_sdk::HostWindowCapabilities",
        "ffi_resolve_sdl_window_carrier",
    ),
];

const SDL_WINDOW_SURFACE: &[&str] = &[
    "flight_create_sdl_native_event_loop",
    "flight_create_sdl_native_gl_window",
    "flight_create_sdl_native_wgpu_window",
    "flight_create_sdl_host_wgpu_options",
    "flight_run_sdl_host",
    "flight_get_sdl_host_window_appearance_capability",
    "flight_get_sdl_host_window_attention_capability",
    "flight_get_sdl_host_window_focus_capability",
    "flight_get_sdl_host_window_fullscreen_capability",
    "flight_get_sdl_host_window_geometry_capability",
    "flight_get_sdl_host_window_lifecycle_capability",
    "flight_get_sdl_host_window_size_constraints_capability",
    "flight_get_sdl_host_window_state_capability",
    "flight_get_sdl_host_window_visibility_capability",
    "flight_get_sdl_host_window_z_order_capability",
    "flight_get_sdl_host_window_capabilities",
    "flight_get_sdl_host_app_loop_capability",
    "flight_get_sdl_host_app_locale_capability",
    "flight_get_sdl_host_preferred_locale",
    "flight_get_sdl_preferred_locale",
    "flight_get_sdl_user_folder",
    "flight_request_sdl_host_pointer_lock",
    "flight_poll_sdl_host_pointer_lock",
    "flight_is_sdl_host_pointer_lock_pending",
    "flight_is_sdl_host_transparent",
    "flight_set_sdl_host_options_transparent",
    "flight_set_sdl_host_options_render_backend",
    "flight_set_sdl_host_options_gl_share_with",
    "flight_sdl_host_shares_gl_objects",
    "flight_create_sdl_native_window_from_options",
    "flight_create_sdl_native_wgpu_window_with_transparency",
    "flight_get_sdl_host_app_path_capability",
    "flight_get_sdl_host_power_capabilities",
    "flight_get_sdl_host_power_keep_awake_capability",
    "flight_set_sdl_host_display_keep_awake",
    "flight_get_sdl_host_screen_display_mode_capability",
    "flight_get_sdl_host_screen_query_capability",
    "flight_set_sdl_host_cursor",
    "flight_get_sdl_host_canvas_capability",
    "flight_get_sdl_host_input_drop_file_capability",
    "flight_get_sdl_host_input_focus_capability",
    "flight_get_sdl_host_gamepad_rumble_capability",
    "flight_get_sdl_host_input_ingress_capability",
    "flight_get_sdl_host_input_cursor_position_capability",
    "flight_get_sdl_host_input_text_input_capability",
    "flight_get_sdl_host_element_fullscreen_capability",
    "flight_get_sdl_host_fullscreen_target",
    "flight_get_sdl_host_input_pointer_lock_capability",
    "flight_get_sdl_host_pointer_lock_target",
    "flight_get_sdl_host_window_resize_target",
    "flight_get_sdl_host_native_window",
    "flight_get_sdl_host_window_attach_capability",
    "flight_get_sdl_host_input_source",
    "flight_get_sdl_host_lifecycle_capability",
    "flight_get_sdl_host_shell_external_capability",
    "flight_get_sdl_host_gl_capability",
    "flight_get_sdl_host_wgpu_capability",
    "flight_get_sdl_host_wgpu_device",
    "flight_create_sdl_host_surface",
    "flight_create_sdl_host_render_target",
];

const SDL_HOST_EXCLUDED: &[(&str, &str)] = &[
    (
        "get_sdl_host_gl_context_owner",
        "the C host handle is itself the GL context owner every GL call resolves through",
    ),
    ("capture_sdl_service_audio", SDL_RUST_SERVICE_CAPABILITY),
    ("create_sdl_service_host", SDL_RUST_SERVICE_CAPABILITY),
    (
        "create_sdl_service_host_options",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    ("destroy_sdl_service_host", SDL_RUST_SERVICE_CAPABILITY),
    ("explain_sdl_audio_handle", SDL_RUST_SERVICE_CAPABILITY),
    ("explain_sdl_service_failure", SDL_RUST_SERVICE_CAPABILITY),
    (
        "get_sdl_service_audio_capabilities",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_audio_device_status",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_clipboard_capabilities",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_dialog_capabilities",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_file_system_capabilities",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_gamepad_connection",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_gamepad_events",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "set_sdl_service_gamepad_raw_mapped",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_gamepad_input_ingress_capability",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_gamepad_input_source",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_gamepad_rumble_capability",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_power_keep_awake_capability",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_preferences_capabilities",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_software_audio_mixer",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_spawn_capability",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    (
        "get_sdl_service_timer_capability",
        SDL_RUST_SERVICE_CAPABILITY,
    ),
    ("pump_sdl_service_host", SDL_RUST_SERVICE_CAPABILITY),
    (
        "is_sdl_host_wgpu_frame_open",
        "an internal host readiness check used before releasing a window",
    ),
    ("build_sdl_gamepad_axis_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_gamepad_button_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_raw_gamepad_axis_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_raw_gamepad_button_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_keyboard_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_pointer_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_text_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_touch_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_trigger_data", SDL_INPUT_TRANSLATION),
    ("build_sdl_wheel_data", SDL_INPUT_TRANSLATION),
    ("connect_sdl_gamepad_id", SDL_INPUT_TRANSLATION),
    ("create_sdl_gamepad_id_map", SDL_INPUT_TRANSLATION),
    ("disconnect_sdl_gamepad_id", SDL_INPUT_TRANSLATION),
    ("get_sdl_gamepad_id", SDL_INPUT_TRANSLATION),
    ("get_sdl_gamepad_joystick_id", SDL_INPUT_TRANSLATION),
    ("get_sdl_host_gl_capabilities", SDL_WITHDRAWN_CAPABILITY),
    ("get_sdl_host_canvas_capabilities", SDL_WITHDRAWN_CAPABILITY),
    ("get_sdl_host_screen_capabilities", SDL_WITHDRAWN_CAPABILITY),
    (
        "get_sdl_host_surface_capabilities",
        SDL_WITHDRAWN_CAPABILITY,
    ),
    (
        "get_sdl_host_surface_display_capability",
        SDL_WITHDRAWN_CAPABILITY,
    ),
    (
        "get_sdl_host_surface_resize_capability",
        SDL_WITHDRAWN_CAPABILITY,
    ),
    ("get_sdl_host_wgpu_capabilities", SDL_WGPU_PATH),
    ("create_sdl_event_loop", SDL_NATIVE_LOOP_OWNER),
    ("get_sdl_host_display_handle", NATIVE_WINDOW_RAW_HANDLES),
    ("get_sdl_host_window_handle", NATIVE_WINDOW_RAW_HANDLES),
    ("create_sdl_event_loop_host", SDL_NATIVE_LOOP_OWNER),
    ("destroy_sdl_event_loop", SDL_NATIVE_LOOP_OWNER),
    (
        "get_sdl_host_wgpu_format",
        "a native format used internally to create the canonical C render target",
    ),
    ("normalize_sdl_gamepad_stick", SDL_INPUT_TRANSLATION),
    ("normalize_sdl_gamepad_trigger", SDL_INPUT_TRANSLATION),
    (
        "request_sdl_host_exit",
        "the C blocking run uses this internally when its callback returns false",
    ),
    ("sdl_timestamp_milliseconds", SDL_INPUT_TRANSLATION),
    ("translate_sdl_gamepad_axis", SDL_INPUT_TRANSLATION),
    ("translate_sdl_gamepad_button", SDL_INPUT_TRANSLATION),
    ("translate_sdl_key", SDL_INPUT_TRANSLATION),
    ("translate_sdl_modifiers", SDL_INPUT_TRANSLATION),
    ("translate_sdl_mouse_button", SDL_INPUT_TRANSLATION),
    ("translate_sdl_scancode", SDL_INPUT_TRANSLATION),
];

const SDL_RUST_SERVICE_CAPABILITY: &str =
    "opt-in Rust native services use a separate service owner from the SDL GL C host";
const SDL_INPUT_TRANSLATION: &str =
    "event translation the host applies internally to SDL event values C never holds";
pub(crate) const NATIVE_WINDOW_RAW_HANDLES: &str =
    "C reads the window's raw platform handles through flight_get_native_window_descriptor";
const SDL_NATIVE_LOOP_OWNER: &str =
    "C shares one SDL event loop through its native loop owner and window constructors";
const SDL_WGPU_PATH: &str = "C borrows the selected WGPU capability from the SDL window host";
const SDL_WITHDRAWN_CAPABILITY: &str = "host capability records are withdrawn from the C ABI";

/// The generated wrappers of one enabled host feature, and the names that join the reachability
/// surface: every lowered crate function and value accessor, not the release functions.
pub struct HostSection {
    pub output: String,
    pub surface: Vec<String>,
    pub report: Vec<String>,
}

/// Checks that `exports`, the public functions of the feature's crate, are exactly the functions
/// the feature lowers. Returns the exports nothing lowers and the lowerings no export backs.
pub fn check_host_scan_membership(
    feature: &HostFeature,
    exports: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    // The GL section is an ABI owner over the ordinary render-GL scan, not a second scan of that
    // crate's exports. Its hand-lowered functions are checked by the backend policy inventory.
    if feature.feature == GL_FEATURE.feature || feature.feature == CALLER_WGPU_FEATURE.feature {
        return Ok(());
    }
    if feature.feature == audio_codecs_host_section::FEATURE.feature {
        return audio_codecs_host_section::check_exports(exports);
    }
    if feature.feature == media_foundation_host_section::FEATURE.feature {
        return media_foundation_host_section::check_exports(exports);
    }
    if feature.feature == videotoolbox_host_section::FEATURE.feature {
        return videotoolbox_host_section::check_exports(exports);
    }
    if feature.feature == mediacodec_host_section::FEATURE.feature {
        return mediacodec_host_section::check_exports(exports);
    }
    if feature.feature == gstreamer_host_section::FEATURE.feature {
        return gstreamer_host_section::check_exports(exports);
    }
    if feature.feature == audiotoolbox_host_section::FEATURE.feature {
        return audiotoolbox_host_section::check_exports(exports);
    }
    if feature.feature == openal_host_section::FEATURE.feature {
        return openal_host_section::check_exports(exports);
    }
    if feature.feature == image_codecs_host_section::FEATURE.feature {
        return image_codecs_host_section::check_exports(exports);
    }
    if feature.feature == image_wgpu_host_section::FEATURE.feature {
        return image_wgpu_host_section::check_exports(exports);
    }
    if feature.feature == net_host_section::FEATURE.feature {
        return net_host_section::check_exports(exports);
    }
    if feature.feature == canvas_host_section::FEATURE.feature {
        return canvas_host_section::check_exports(exports);
    }
    if feature.feature == canvas_gl_host_section::FEATURE.feature {
        return canvas_gl_host_section::check_exports(exports);
    }
    if feature.feature == canvas_wgpu_host_section::FEATURE.feature {
        return canvas_wgpu_host_section::check_exports(exports);
    }
    if feature.feature == platform_native_host_section::FEATURE.feature {
        return platform_native_host_section::check_exports(exports);
    }
    if feature.feature == shell_host_section::FEATURE.feature {
        return shell_host_section::check_exports(exports);
    }
    if feature.feature == sdl_services_section::FEATURE.feature {
        return sdl_services_section::check_exports(exports);
    }
    if feature.feature == text_host_section::FEATURE.feature {
        return text_host_section::check_exports(exports);
    }
    if feature.feature == video_gl_host_section::FEATURE.feature {
        return video_gl_host_section::check_exports(exports);
    }
    if feature.feature == video_wgpu_host_section::FEATURE.feature {
        return video_wgpu_host_section::check_exports(exports);
    }
    if feature.feature == winit_host_section::FEATURE.feature {
        return winit_host_section::check_exports(exports);
    }
    let lowered: std::collections::BTreeSet<String> = feature
        .lowerings
        .iter()
        .map(|(source, _)| source.to_string())
        .collect();
    let excluded: std::collections::BTreeSet<String> = feature
        .excluded
        .iter()
        .map(|(source, _)| source.to_string())
        .collect();
    let both: Vec<_> = lowered.intersection(&excluded).cloned().collect();
    let decided: std::collections::BTreeSet<String> = lowered.union(&excluded).cloned().collect();
    let unlowered: Vec<_> = exports.difference(&decided).cloned().collect();
    let unbacked: Vec<_> = decided.difference(exports).cloned().collect();
    if unlowered.is_empty() && unbacked.is_empty() && both.is_empty() {
        return Ok(());
    }
    return Err(format!(
        "the {} feature must lower or exclude exactly the public functions of {}: unlowered {unlowered:?}, unbacked {unbacked:?}, both lowered and excluded {both:?}",
        feature.feature, feature.crate_dir
    ));
}

/// The public functions of a host crate: every `pub fn` declared at module level in its `src`
/// files outside tests. A host crate re-exports its modules from the crate root, so these are its
/// public functions.
pub fn collect_host_exports(source_files: &[String]) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for content in source_files {
        let file = syn::parse_file(content).expect("a host crate source file parses");
        for item in file.items {
            if let syn::Item::Fn(function) = item
                && matches!(function.vis, syn::Visibility::Public(_))
            {
                out.insert(function.sig.ident.to_string());
            }
        }
    }
    return out;
}

/// The wrappers for `feature`, each carrying the feature's section tag.
/// Adds the canvas host constructor that draws text through a text host to the host-canvas
/// section, for a build that also carries the host-text section.
pub fn append_canvas_text_host_glue(section: &mut HostSection) {
    canvas_host_section::append_text_host_glue(section);
}

pub fn generate_host_section(feature: &HostFeature) -> HostSection {
    if feature.feature == CALLER_WGPU_FEATURE.feature {
        return HostSection {
            output: include_str!("caller_wgpu_glue.rs").to_string(),
            surface: CALLER_WGPU_SURFACE
                .iter()
                .map(|name| name.to_string())
                .collect(),
            report: Vec::new(),
        };
    }
    if feature.feature == NATIVE_LOOP_FEATURE.feature {
        let mut output = include_str!("native_loop_glue.rs").to_string();
        output.push_str(include_str!("desktop_window_glue.rs"));
        // The native-window record is defined by exactly one generated section: the caller-WGPU
        // section when it is built, otherwise this one.
        // A build script sees features as CARGO_FEATURE_* variables; the test crate sees them as cfg.
        let caller_wgpu = std::env::var_os("CARGO_FEATURE_CALLER_WGPU").is_some()
            || cfg!(feature = "caller-wgpu");
        if !caller_wgpu {
            output.push_str(include_str!("native_window_descriptor_glue.rs"));
        }
        return HostSection {
            output,
            surface: NATIVE_LOOP_SURFACE
                .iter()
                .map(|name| name.to_string())
                .collect(),
            report: vec![
                "native-loop direct caller-owned event loop and window lifecycle".to_string(),
            ],
        };
    }
    if feature.feature == audio_codecs_host_section::FEATURE.feature {
        return audio_codecs_host_section::generate();
    }
    if feature.feature == media_foundation_host_section::FEATURE.feature {
        return media_foundation_host_section::generate();
    }
    if feature.feature == videotoolbox_host_section::FEATURE.feature {
        return videotoolbox_host_section::generate();
    }
    if feature.feature == mediacodec_host_section::FEATURE.feature {
        return mediacodec_host_section::generate();
    }
    if feature.feature == gstreamer_host_section::FEATURE.feature {
        return gstreamer_host_section::generate();
    }
    if feature.feature == audiotoolbox_host_section::FEATURE.feature {
        return audiotoolbox_host_section::generate();
    }
    if feature.feature == openal_host_section::FEATURE.feature {
        return openal_host_section::generate();
    }
    if feature.feature == image_codecs_host_section::FEATURE.feature {
        return image_codecs_host_section::generate();
    }
    if feature.feature == image_wgpu_host_section::FEATURE.feature {
        return image_wgpu_host_section::generate();
    }
    if feature.feature == net_host_section::FEATURE.feature {
        return net_host_section::generate();
    }
    if feature.feature == canvas_host_section::FEATURE.feature {
        return canvas_host_section::generate();
    }
    if feature.feature == canvas_gl_host_section::FEATURE.feature {
        return canvas_gl_host_section::generate();
    }
    if feature.feature == canvas_wgpu_host_section::FEATURE.feature {
        return canvas_wgpu_host_section::generate();
    }
    if feature.feature == platform_native_host_section::FEATURE.feature {
        return platform_native_host_section::generate();
    }
    if feature.feature == shell_host_section::FEATURE.feature {
        return shell_host_section::generate();
    }
    if feature.feature == sdl_services_section::FEATURE.feature {
        return sdl_services_section::generate();
    }
    if feature.feature == text_host_section::FEATURE.feature {
        return text_host_section::generate();
    }
    if feature.feature == video_gl_host_section::FEATURE.feature {
        return video_gl_host_section::generate();
    }
    if feature.feature == video_wgpu_host_section::FEATURE.feature {
        return video_wgpu_host_section::generate();
    }
    if feature.feature == winit_host_section::FEATURE.feature {
        return winit_host_section::generate();
    }
    let section = format!("#[doc = \"{SECTION_DOC_PREFIX}{}\"]\n", feature.guard);
    let mut output = String::new();
    output.push_str(feature.support);
    let mut surface = Vec::new();
    let selected_wrappers: Vec<&HostWrapper> = feature
        .wrappers
        .iter()
        .filter(|wrapper| {
            if feature.feature == GL_FEATURE.feature {
                return !wrapper.name.contains("_sdl_");
            }
            if feature.feature == SDL_FEATURE.feature {
                return wrapper.name.contains("_sdl_");
            }
            return true;
        })
        .collect();
    for wrapper in &selected_wrappers {
        let source = if feature.feature == GL_FEATURE.feature {
            wrapper
                .source
                .replace(
                    "SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused.",
                    "GL context calls must come from the thread that created the context owner, with that exact native context current; on any other thread every handle is refused.",
                )
                .replace(
                    "SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current).",
                    "GL context calls must come from the thread that created the context owner, with that exact native context current.",
                )
                .replace(
                    "SDL window operations outside that registry",
                    "non-GL operations outside that registry",
                )
                .replace("SDL GL host", "GL context owner")
                .replace("SDL GL state", "GL state")
                .replace("SDL GL registry", "GL registry")
                .replace("SDL GL", "GL")
        } else {
            wrapper.source.to_string()
        };
        output.push_str(&section);
        output.push_str(&source);
        output.push('\n');
        if wrapper.surface {
            surface.push(wrapper.name.to_string());
        }
    }
    let window_surface = if feature.feature == SDL_FEATURE.feature {
        output.push_str(include_str!("sdl_window_glue.rs"));
        surface.extend(SDL_WINDOW_SURFACE.iter().map(|name| name.to_string()));
        SDL_WINDOW_SURFACE
    } else {
        &[]
    };
    let lowered: std::collections::BTreeSet<&str> =
        feature.lowerings.iter().map(|(_, c)| *c).collect();
    let emitted: std::collections::BTreeSet<&str> = selected_wrappers
        .iter()
        .map(|wrapper| wrapper.name)
        .chain(window_surface.iter().copied())
        .collect();
    let missing: Vec<_> = lowered.difference(&emitted).collect();
    assert!(
        missing.is_empty(),
        "lowerings without a wrapper: {missing:?}"
    );
    let report = feature
        .lowerings
        .iter()
        .map(|(source, c)| format!("{} {c} <- {source}", feature.feature))
        .collect();
    return HostSection {
        output,
        surface,
        report,
    };
}

/// The header contract every SDK wrapper that consumes a host-lent carrier carries.
pub const LENT_CARRIER_CONTRACT: &str = "With a host section built in, a registry token must name a carrier of the expected kind lent by a live host. A stale token, a token of another kind or a token used outside its host's thread contract returns the failure value before the carrier is read. WGPU devices and host-only capabilities require live host tokens. Canvas capabilities also support SDK-owned values. Use flight_explain_wgpu_device_handle to check a device. Mixed raw and lent inputs reject known live Flight boxes of another type before access. Unregistered SDK pointers still require the declared type and lifetime.";

/// The carrier types a headless host lends and the resolver that turns a lent handle back into the
/// carrier its live host holds.
const HEADLESS_LENT_CARRIERS: &[(&str, &str)] = &[
    (
        "*const flight_sdk::HostWgpuCapability",
        "ffi_resolve_headless_lent_capability",
    ),
    (
        "*const flight_sdk::SurfaceRef",
        "ffi_resolve_headless_lent_surface",
    ),
    (
        "*const flight_sdk::WgpuDevice",
        "ffi_resolve_headless_lent_device",
    ),
    (
        "*const flight_sdk::WgpuRenderTarget",
        "ffi_resolve_headless_lent_render_target",
    ),
];

/// Rewrites every generated wrapper outside the host sections that takes a host-lent carrier so
/// that it resolves each such argument to the carrier its live host holds before anything else
/// reads it, returning its failure value otherwise, and borrows the resolved clone in place of the
/// caller's pointer. Returns the rewritten source and the rewritten wrapper names.
// The statement a wrapper runs when `param` is NULL (`if param.is_null() { <statement> }`), if it
// has one.
fn get_null_refusal(wrapper: &str, param: &str) -> Option<String> {
    let check = format!("if {param}.is_null() {{ ");
    let start = wrapper.find(&check)? + check.len();
    let length = wrapper[start..].find(" }")?;
    return Some(wrapper[start..start + length].to_string());
}

// A WGPU device and its host capability are issued only as host loans. Aligned
// SDK pointers (including render states) must never enter their raw borrow path.
const DEVICE: &str = "*const flight_sdk::WgpuDevice";

// Among lent host capabilities only canvas also has raw SDK producers
// (flight_get_canvas_host and flight_get_canvas_host_surface).
fn requires_host_loan(carrier: &str) -> bool {
    carrier == DEVICE
        || (carrier.starts_with("*const flight_sdk::Host")
            && carrier != "*const flight_sdk::HostCanvasCapability")
}

pub fn is_device_snapshot(qualified: &str) -> bool {
    matches!(
        qualified,
        "flight_sdk::WgpuDeviceLimits" | "flight_sdk::WgpuDeviceDownlevelFlags"
    )
}

pub fn device_handle_explanation(features: &[&HostFeature]) -> String {
    let mut resolvers = features
        .iter()
        .flat_map(|f| f.lent_carriers)
        .filter_map(|&(ty, resolver)| (ty == DEVICE).then_some(resolver));
    let Some(first) = resolvers.next() else {
        return String::new();
    };
    let mut resolve = format!("{first}(device)");
    for resolver in resolvers {
        resolve.push_str(&format!(".or_else(|| {resolver}(device))"));
    }
    return format!(
        r#"
#[doc = "flight-ffi contract|Checks a borrowed device without dereferencing a caller pointer. Returns available, null-device, expected-host-device or invalid-device-loan (wrong kind, expired or wrong thread)."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_wgpu_device_handle(device: *const flight_sdk::WgpuDevice) -> *mut std::ffi::c_char {{
    let status = if device.is_null() {{
        "null-device"
    }} else if !ffi_is_registry_token_shaped(device.addr()) {{
        "expected-host-device"
    }} else if {resolve}.is_none() {{
        "invalid-device-loan"
    }} else {{
        "available"
    }};
    std::ffi::CString::new(status).unwrap().into_raw()
}}
"#
    );
}

pub fn carrier_failure(signature: &str, returns: &str, wrapper: &str, param: &str) -> String {
    return match returns.strip_prefix("-> ").map(str::trim) {
        // An async wrapper completes exactly once: a refused lent argument completes the
        // callback with the refusal instead of returning silently.
        None if signature.contains("complete_fn: Option<extern \"C\" fn(") => {
            format!(
                "if let Some(complete_fn) = complete_fn {{ complete_fn(complete_ctx, {}, crate::async_callback::get_ffi_async_refusal_string()); }} return;",
                async_completion_empty_value(signature)
            )
        }
        None => "return;".to_string(),
        Some("bool") => "return false;".to_string(),
        Some(ty) if ty.starts_with("*mut ") => "return std::ptr::null_mut();".to_string(),
        Some(ty) if ty.starts_with("*const ") => "return std::ptr::null();".to_string(),
        // A value return refuses a dead token as the wrapper refuses NULL for that argument, so
        // an enum with a declared default answers a stale token with that default too.
        Some(_) => get_null_refusal(wrapper, param)
            .unwrap_or_else(|| "return Default::default();".to_string()),
    };
}

pub fn guard_lent_carrier_consumers(
    generated: &str,
    features: &[&HostFeature],
) -> (String, Vec<String>) {
    let mut resolvers = std::collections::BTreeMap::<&str, Vec<&str>>::new();
    for feature in features {
        for (carrier, resolver) in feature.lent_carriers {
            resolvers.entry(carrier).or_default().push(resolver);
        }
    }
    let mut out = String::with_capacity(generated.len());
    let mut guarded = Vec::new();
    let mut rest = generated;
    let marker = "pub unsafe extern \"C\" fn ";
    let line_marker = format!("\n{marker}");
    while let Some(at) = rest.find(&line_marker).map(|index| index + 1) {
        let (before, from) = rest.split_at(at);
        let end = from.find("\n}\n").map_or(from.len(), |index| index + 3);
        let (wrapper, after) = from.split_at(end);
        rest = after;
        out.push_str(before);
        let signature = wrapper.lines().next().unwrap_or_default();
        let (Some(open), Some(close)) = (signature.find('('), signature.rfind(')')) else {
            out.push_str(wrapper);
            continue;
        };
        let name = &signature[marker.len()..open];
        // A `*mut` carrier is one the wrapper consumes: a lent token is resolved to a clone of the
        // live carrier rather than reclaimed as a box.
        let lent: Vec<_> = signature[open + 1..close]
            .split(", ")
            .filter_map(|param| param.split_once(": "))
            .filter_map(|(param, ty)| {
                let (lookup, consumed) = match ty.strip_prefix("*mut ") {
                    Some(inner) => (format!("*const {inner}"), true),
                    None => (ty.to_string(), false),
                };
                return resolvers
                    .get(lookup.as_str())
                    .map(|resolvers| (param, resolvers, consumed, requires_host_loan(&lookup)));
            })
            .collect();
        if lent.is_empty() || name.contains("headless") {
            out.push_str(wrapper);
            continue;
        }
        let returns = signature[close + 1..].trim().trim_end_matches('{').trim();
        let failure = carrier_failure(signature, returns, wrapper, lent[0].0);
        let mut lines: Vec<String> = wrapper.lines().map(str::to_string).collect();
        let mut insert_at = 1;
        while lines.get(insert_at).is_some_and(|line| {
            return line
                .trim_start()
                .starts_with("let Some(_bracket_state_claim)");
        }) {
            insert_at += 1;
        }
        let mut body = lines.split_off(insert_at).join("\n");
        // The snapshots share the typed WGPU registry with caller resources. Keep
        // their C signatures stable while preventing reads and frees as another type.
        if returns
            .strip_prefix("-> *mut ")
            .is_some_and(is_device_snapshot)
        {
            let issue = "Some(v) => Box::into_raw(Box::new(v))";
            assert_eq!(
                body.matches(issue).count(),
                1,
                "{name}: expected one device snapshot"
            );
            body = body.replace(issue, "Some(v) => ffi_issue_wgpu_caller_value(v).cast()");
        }
        for (param, resolvers, consumed, loan_only) in lent {
            let (first, rest) = resolvers.split_first().expect("a carrier has a resolver");
            let arg = if consumed {
                format!("{param}.cast_const()")
            } else {
                param.to_string()
            };
            let mut resolve = format!("{first}({arg})");
            for resolver in rest {
                resolve.push_str(&format!(".or_else(|| {resolver}({arg}))"));
            }
            if loan_only {
                assert!(!consumed, "{name}: host loans cannot transfer ownership");
                let borrow = format!("unsafe {{ &*{param} }}");
                assert_eq!(
                    body.matches(&borrow).count(),
                    1,
                    "{name}: expected one borrow of {param}"
                );
                // Bind the reference so chained calls such as .clone() keep their receiver.
                body = body.replace(&borrow, &format!("lent_{param}"));
                lines.push(format!(
                    "    if !ffi_is_registry_token_shaped({param}.addr()) {{ {failure} }}\n    let Some(lent_{param}) = {resolve} else {{ {failure} }};\n    let lent_{param} = &lent_{param};"
                ));
                continue;
            }
            if consumed {
                let take = format!("*unsafe {{ Box::from_raw({param}) }}");
                assert_eq!(
                    body.matches(&take).count(),
                    1,
                    "{name}: the consumed lent {param} must be taken exactly once"
                );
                body = body.replace(
                    &take,
                    &format!("match lent_{param} {{ Some(lent) => lent, None => {take} }}"),
                );
                lines.push(format!(
                    "    let lent_{param} = if ffi_is_registry_token_shaped({param}.addr()) {{ let Some(lent) = {resolve} else {{ {failure} }}; Some(lent) }} else {{ None }};"
                ));
                continue;
            }
            let borrow = format!("unsafe {{ &*{param} }}");
            assert_eq!(
                body.matches(&borrow).count(),
                1,
                "{name}: the lent {param} must be borrowed exactly once"
            );
            body = body.replace(
                &borrow,
                &format!("match &lent_{param} {{ Some(lent) => lent, None => {borrow} }}"),
            );
            lines.push(format!(
                "    let lent_{param} = if ffi_is_registry_token_shaped({param}.addr()) {{ let Some(lent) = {resolve} else {{ {failure} }}; Some(lent) }} else {{ None }};"
            ));
        }
        lines.push(body);
        let attribute = "#[unsafe(no_mangle)]\n";
        if out.ends_with(attribute) {
            out.truncate(out.len() - attribute.len());
            out.push_str(&format!(
                "#[doc = \"flight-ffi contract|{LENT_CARRIER_CONTRACT}\"]\n"
            ));
            out.push_str(attribute);
        }
        out.push_str(&lines.join("\n"));
        if wrapper.ends_with('\n') {
            out.push('\n');
        }
        guarded.push(name.to_string());
    }
    out.push_str(rest);
    return (out, guarded);
}

// The empty value an async wrapper's completion delivers with an error: the value parameter of
// `complete_fn: Option<extern "C" fn(ctx, VALUE, error)>`.
fn async_completion_empty_value(signature: &str) -> &'static str {
    let value = signature
        .split_once("complete_fn: Option<extern \"C\" fn(")
        .and_then(|(_, rest)| rest.split(", ").nth(1))
        .unwrap_or("");
    return match value.trim() {
        ty if ty.starts_with("*mut ") => "std::ptr::null_mut()",
        ty if ty.starts_with("*const ") => "std::ptr::null()",
        "bool" => "false",
        "f32" => "f32::NAN",
        "f64" => "f64::NAN",
        "i8" | "i16" | "i32" | "i64" | "isize" => "-1",
        _ => "0",
    };
}

/// One generated C function of a host section: its name, whether it joins the reachability
/// surface, and its Rust source.
pub struct HostWrapper {
    pub name: &'static str,
    pub surface: bool,
    pub source: &'static str,
}

// The registry of live headless hosts and of the carriers each one lends to C. Every handle is a
// registry token of its own family (registry_tokens.rs) and is never dereferenced: a host handle
// names a host entry, and a lent device, capability, surface or render target handle names a lent
// carrier the host still holds. A consumer resolves a lent handle to a clone of the carrier, which
// owns its shared GPU handles for the length of the call, so nothing reads through a pointer the
// caller supplied. Destroying a host first removes every handle it lent, then releases its resources,
// so a handle used afterwards, or one forged, stale, of another family or of another host's
// destroyed carrier, resolves to nothing and the call returns its failure value.
const HEADLESS_SUPPORT_TEMPLATE: &str = r#"// native host: flight-host-headless
pub struct FfiHeadlessHostHandle {
    _token_only: [u8; 0],
}
// Lets a test make this thread's next mints fail as an exhausted sequence would, without touching
// the process-wide counter other tests draw from (registry_tokens.rs).
#[cfg(test)]
fn set_registry_token_sequence_exhausted_for_test(exhausted: bool) {
    FFI_REGISTRY_TOKEN_SEQUENCE_EXHAUSTED.with(|flag| flag.set(exhausted));
}
// A carrier a live host lends, held by the registry under its lent handle.
#[derive(Clone)]
enum FfiHeadlessLent {
    Capability(flight_sdk::HostWgpuCapability),
    Device(flight_sdk::WgpuDevice),
    RenderTarget(flight_sdk::WgpuRenderTarget),
    Surface(flight_sdk::SurfaceRef),
}
struct FfiHeadlessHostEntry {
    host: Box<flight_host_headless::HeadlessHost>,
    capability: usize,
    device: usize,
    lent: Vec<usize>,
}
struct FfiHeadlessHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiHeadlessHostEntry>,
    lent: std::collections::BTreeMap<usize, FfiHeadlessLent>,
}
static FFI_HEADLESS_HOSTS: std::sync::Mutex<FfiHeadlessHostRegistry> = std::sync::Mutex::new(FfiHeadlessHostRegistry {
    hosts: std::collections::BTreeMap::new(),
    lent: std::collections::BTreeMap::new(),
});
// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_headless_hosts() -> std::sync::MutexGuard<'static, FfiHeadlessHostRegistry> {
    return FFI_HEADLESS_HOSTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}
// Runs `body` with the live host `host` names, under the registry lock and inside a panic boundary;
// `None` for NULL, a handle of another family, a handle no live host holds, or a contained panic.
fn ffi_with_headless_host<R>(host: *mut FfiHeadlessHostHandle, body: impl FnOnce(&mut FfiHeadlessHostRegistry, usize) -> R) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_HEADLESS_HOST_TOKEN_TAG) {
        return None;
    }
    let mut registry = ffi_headless_hosts();
    if !registry.hosts.contains_key(&token) {
        return None;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        inject_headless_host_fault("host");
        return body(&mut registry, token);
    }))
    .ok();
}
// Lends `carrier` from the host `token` names under a new handle of the family `tag`; None when the
// token sequence is exhausted.
fn ffi_lend_headless_carrier(registry: &mut FfiHeadlessHostRegistry, token: usize, tag: usize, carrier: FfiHeadlessLent) -> Option<usize> {
    let handle = ffi_mint_registry_token(tag)?;
    registry.lent.insert(handle, carrier);
    registry.hosts.get_mut(&token)?.lent.push(handle);
    return Some(handle);
}
// The carrier a lent handle of the family `tag` names, while its host lives.
fn ffi_resolve_headless_lent(handle: usize, tag: usize) -> Option<FfiHeadlessLent> {
    if !ffi_is_registry_token(handle, tag) {
        return None;
    }
    return ffi_headless_hosts().lent.get(&handle).cloned();
}
fn ffi_resolve_headless_lent_capability(handle: *const flight_sdk::HostWgpuCapability) -> Option<flight_sdk::HostWgpuCapability> {
    return match ffi_resolve_headless_lent(handle.addr(), FFI_HEADLESS_CAPABILITY_TOKEN_TAG)? {
        FfiHeadlessLent::Capability(capability) => Some(capability),
        _ => None,
    };
}
fn ffi_resolve_headless_lent_device(handle: *const flight_sdk::WgpuDevice) -> Option<flight_sdk::WgpuDevice> {
    return match ffi_resolve_headless_lent(handle.addr(), FFI_HEADLESS_DEVICE_TOKEN_TAG)? {
        FfiHeadlessLent::Device(device) => Some(device),
        _ => None,
    };
}
fn ffi_resolve_headless_lent_render_target(handle: *const flight_sdk::WgpuRenderTarget) -> Option<flight_sdk::WgpuRenderTarget> {
    return match ffi_resolve_headless_lent(handle.addr(), FFI_HEADLESS_RENDER_TARGET_TOKEN_TAG)? {
        FfiHeadlessLent::RenderTarget(target) => Some(target),
        _ => None,
    };
}
fn ffi_resolve_headless_lent_surface(handle: *const flight_sdk::SurfaceRef) -> Option<flight_sdk::SurfaceRef> {
    return match ffi_resolve_headless_lent(handle.addr(), FFI_HEADLESS_SURFACE_TOKEN_TAG)? {
        FfiHeadlessLent::Surface(surface) => Some(surface),
        _ => None,
    };
}
// The screen target behind a render target handle a live host lent.
fn ffi_find_headless_screen_render_target(target: *const flight_sdk::WgpuRenderTarget) -> Option<flight_sdk::Ref<flight_sdk::WgpuScreenRenderTarget>> {
    return match ffi_resolve_headless_lent_render_target(target)? {
        flight_sdk::WgpuRenderTarget::Screen(screen) => Some(screen),
        flight_sdk::WgpuRenderTarget::Texture(_) => None,
    };
}
// Removes the host `token` names and every handle it lent, in one critical section, so no handle of
// it resolves after this returns; the removed entry and carriers are freed by the caller.
fn ffi_take_headless_host(token: usize) -> Option<(FfiHeadlessHostEntry, Vec<FfiHeadlessLent>)> {
    if !ffi_is_registry_token(token, FFI_HEADLESS_HOST_TOKEN_TAG) {
        return None;
    }
    let mut registry = ffi_headless_hosts();
    let entry = registry.hosts.remove(&token)?;
    let carriers = entry.lent.iter().filter_map(|handle| registry.lent.remove(handle)).collect();
    return Some((entry, carriers));
}
// Releases what a destroyed host lent, then the host's share of its device. A screen target nothing
// else holds has its GPU textures freed now; one an open pass or an in-flight call still holds is
// only dropped here, and its last holder frees it, so no GPU storage is destroyed under a user. The
// device is never destroyed explicitly: it is torn down when the last render state, pass or target
// built over it drops.
fn ffi_destroy_headless_host_entry(mut entry: FfiHeadlessHostEntry, carriers: Vec<FfiHeadlessLent>) {
    for carrier in carriers {
        if let FfiHeadlessLent::RenderTarget(flight_sdk::WgpuRenderTarget::Screen(screen)) = carrier
            && let Ok(screen) = std::sync::Arc::try_unwrap(screen)
        {
            flight_sdk::destroy_wgpu_screen_render_target(&mut screen.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner));
        }
    }
    flight_host_headless::destroy_headless_host(&mut entry.host);
}
fn ffi_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', "")).map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}
// A C read-back timeout: negative waits without limit, and a timeout longer than u32::MAX
// milliseconds waits u32::MAX.
fn ffi_optional_timeout_ms(timeout_ms: i64) -> Option<u32> {
    if timeout_ms < 0 {
        return None;
    }
    return Some(u32::try_from(timeout_ms).unwrap_or(u32::MAX));
}
#[cfg(test)]
std::thread_local! {
    static FFI_HEADLESS_HOST_FAULT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
// Panics at `point` once when a test asked for it, inside the call's panic boundary, so a test can
// prove every host call contains a panic and returns its failure value.
#[cfg(test)]
fn inject_headless_host_fault(point: &'static str) {
    if FFI_HEADLESS_HOST_FAULT.with(|fault| fault.get()) == Some(point) {
        FFI_HEADLESS_HOST_FAULT.with(|fault| fault.set(None));
        panic!("injected headless host {point} fault");
    }
}
#[cfg(not(test))]
fn inject_headless_host_fault(_point: &'static str) {}
#[cfg(test)]
fn set_headless_host_fault(point: Option<&'static str>) {
    FFI_HEADLESS_HOST_FAULT.with(|fault| fault.set(point));
}
#[cfg(test)]
fn count_headless_host_carriers(host: *mut FfiHeadlessHostHandle) -> Option<(usize, usize)> {
    let registry = ffi_headless_hosts();
    let entry = registry.hosts.get(&host.addr())?;
    let mut counts = (0, 0);
    for handle in &entry.lent {
        match registry.lent.get(handle) {
            Some(FfiHeadlessLent::Surface(_)) => counts.0 += 1,
            Some(FfiHeadlessLent::RenderTarget(_)) => counts.1 += 1,
            _ => {}
        }
    }
    return Some(counts);
}
"#;

const HEADLESS_WRAPPERS: &[HostWrapper] = &[
    HostWrapper {
        name: "flight_create_bitmap_from_headless_screen_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Reads the last frame submitted to target back to an owned RGBA bitmap through the SDK's screen-target capture, blocking until it settles; a negative timeout_ms waits without limit, and one longer than 4294967295 milliseconds waits that long. Returns NULL for NULL, for a target no live headless host lent (a destroyed host's targets included), when no frame was captured, or when the read-back fails or outlives timeout_ms; flight_explain_headless_screen_render_target_read_back says which. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_bitmap_ref|flight_sdk::Ref<flight_sdk::Bitmap>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_bitmap_from_headless_screen_render_target(target: *const flight_sdk::WgpuRenderTarget, timeout_ms: i64) -> *mut std::ffi::c_void {
    let Some(screen) = ffi_find_headless_screen_render_target(target) else {
        return std::ptr::null_mut();
    };
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        inject_headless_host_fault("read_back");
        return flight_host_headless::create_bitmap_from_headless_screen_render_target(&screen, ffi_optional_timeout_ms(timeout_ms));
    }));
    return match read {
        Ok(Some(bitmap)) => Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(bitmap)))) as *mut std::ffi::c_void,
        _ => std::ptr::null_mut(),
    };
}"#,
    },
    HostWrapper {
        name: "flight_create_headless_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Opens a real wgpu device on the adapter options choose (NULL takes flight_create_headless_host_options defaults) and returns an owned opaque host; release it with flight_destroy_headless_host. Returns NULL when no acceptable adapter exists or the device request fails; flight_explain_headless_host says which. options is borrowed for this call only. The handle is a registry token, never a pointer to memory, and no registry ever reissues one: a destroyed, unknown, forged or other-family handle, a render pass handle included, makes every host call fail closed. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_headless_host|FfiHeadlessHostHandle"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_headless_host(options: *const flight_host_headless::HeadlessHostOptions) -> *mut FfiHeadlessHostHandle {
    let options = unsafe { options.as_ref() }.copied();
    let created = std::panic::catch_unwind(|| {
        inject_headless_host_fault("create");
        return flight_host_headless::create_headless_host(options.as_ref());
    });
    let Ok(Some(host)) = created else {
        return std::ptr::null_mut();
    };
    let (Some(device), Some(capability)) = (
        flight_host_headless::get_headless_host_wgpu_device(&host).cloned(),
        flight_host_headless::get_headless_host_wgpu_capability(&host).cloned(),
    ) else {
        return std::ptr::null_mut();
    };
    let lent = [FfiHeadlessLent::Device(device), FfiHeadlessLent::Capability(capability)];
    let mut entry = FfiHeadlessHostEntry {
        host: Box::new(host),
        capability: 0,
        device: 0,
        lent: Vec::new(),
    };
    let tokens = (
        ffi_mint_registry_token(FFI_HEADLESS_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_HEADLESS_DEVICE_TOKEN_TAG),
        ffi_mint_registry_token(FFI_HEADLESS_CAPABILITY_TOKEN_TAG),
    );
    let (Some(token), Some(device), Some(capability)) = tokens else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ffi_destroy_headless_host_entry(entry, Vec::new())));
        return std::ptr::null_mut();
    };
    entry.device = device;
    entry.capability = capability;
    entry.lent = vec![device, capability];
    let mut registry = ffi_headless_hosts();
    let [device_carrier, capability_carrier] = lent;
    registry.lent.insert(device, device_carrier);
    registry.lent.insert(capability, capability_carrier);
    registry.hosts.insert(token, entry);
    return std::ptr::without_provenance_mut(token);
}"#,
    },
    HostWrapper {
        name: "flight_create_headless_host_options",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns owned default headless host options: every platform backend, no power preference, and a software adapter accepted when no hardware adapter exists. Set fields with the flight_set_headless_host_options_* accessors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_headless_host_options|flight_host_headless::HeadlessHostOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_headless_host_options() -> *mut flight_host_headless::HeadlessHostOptions {
    return Box::into_raw(Box::new(flight_host_headless::create_headless_host_options()));
}"#,
    },
    HostWrapper {
        name: "flight_create_headless_host_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a width x height RGBA render target with capture read-back enabled, the SDK's own screen render target over a new headless surface, and lends it: the returned target is what flight_begin_wgpu_render_pass draws into and flight_create_bitmap_from_headless_screen_render_target reads back. Every lent handle is a registry token, never a pointer: the SDK functions that take it resolve it to the carrier the live host still holds, and after flight_destroy_headless_host, or for a forged, stale or other-family handle, they return their failure value without reading it. Returns NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_headless_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_headless_host_render_target(host: *mut FfiHeadlessHostHandle, width: u32, height: u32) -> *const flight_sdk::WgpuRenderTarget {
    let lent = ffi_with_headless_host(host, |registry, token| {
        let target = flight_host_headless::create_headless_host_render_target(&registry.hosts[&token].host, width, height)?;
        return ffi_lend_headless_carrier(registry, token, FFI_HEADLESS_RENDER_TARGET_TOKEN_TAG, FfiHeadlessLent::RenderTarget(target));
    });
    return lent.flatten().map_or(std::ptr::null(), std::ptr::without_provenance);
}"#,
    },
    HostWrapper {
        name: "flight_create_headless_host_surface",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a windowless width x height surface (an empty extent is one pixel) and lends it: the returned SurfaceRef is the drawable the SDK's surface and screen-target functions take; its frames are never shown. Every lent handle is a registry token, never a pointer: the SDK functions that take it resolve it to the carrier the live host still holds, and after flight_destroy_headless_host, or for a forged, stale or other-family handle, they return their failure value without reading it. Returns NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_headless_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_headless_host_surface(host: *mut FfiHeadlessHostHandle, width: u32, height: u32) -> *const flight_sdk::SurfaceRef {
    let lent = ffi_with_headless_host(host, |registry, token| {
        let surface = flight_host_headless::create_headless_host_surface(&registry.hosts[&token].host, width, height);
        return ffi_lend_headless_carrier(registry, token, FFI_HEADLESS_SURFACE_TOKEN_TAG, FfiHeadlessLent::Surface(surface));
    });
    return lent.flatten().map_or(std::ptr::null(), std::ptr::without_provenance);
}"#,
    },
    HostWrapper {
        name: "flight_destroy_headless_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Destroys the host now. Every handle it lent stops resolving before anything is released, so a lent device, capability, surface or target used afterwards makes its consumer return its failure value. Each surface and render target it lent is released: a target no open pass or in-flight call holds has its GPU textures freed at once, and one still held is freed by its last holder. The host then releases its share of the device, which is never destroyed under a dependent: render states, passes and targets built over it keep the device alive, finish or fail through their own calls, and are destroyed normally; the device is torn down when the last of them is freed. NULL, a destroyed, unknown or foreign handle is a no-op, so destroying twice is safe. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_headless_host(host: *mut FfiHeadlessHostHandle) {
    let Some((entry, carriers)) = ffi_take_headless_host(host.addr()) else {
        return;
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        inject_headless_host_fault("destroy");
        ffi_destroy_headless_host_entry(entry, carriers);
    }));
}"#,
    },
    HostWrapper {
        name: "flight_explain_headless_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Re-runs the adapter choice and device request flight_create_headless_host would make for options (NULL takes the defaults) and returns an owned explanation: Ready with the adapter creation would open, or why creation returns NULL. The probe device is dropped before returning. Returns NULL only when the host panics. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_headless_host_explanation|flight_host_headless::HeadlessHostExplanation"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_headless_host(options: *const flight_host_headless::HeadlessHostOptions) -> *mut flight_host_headless::HeadlessHostExplanation {
    let options = unsafe { options.as_ref() }.copied();
    let explained = std::panic::catch_unwind(|| {
        inject_headless_host_fault("explain");
        return flight_host_headless::explain_headless_host(options.as_ref());
    });
    return explained.map_or(std::ptr::null_mut(), |explanation| Box::into_raw(Box::new(explanation)));
}"#,
    },
    HostWrapper {
        name: "flight_explain_headless_screen_render_target_read_back",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Explains why flight_create_bitmap_from_headless_screen_render_target would return NULL for target and timeout_ms, re-running the same read-back, and returns an owned explanation. Returns NULL for NULL or for a target no live headless host lent. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_headless_read_back_explanation|flight_host_headless::HeadlessReadBackExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_headless_screen_render_target_read_back(target: *const flight_sdk::WgpuRenderTarget, timeout_ms: i64) -> *mut flight_host_headless::HeadlessReadBackExplanation {
    let Some(screen) = ffi_find_headless_screen_render_target(target) else {
        return std::ptr::null_mut();
    };
    let explained = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        inject_headless_host_fault("explain_read_back");
        return flight_host_headless::explain_headless_screen_render_target_read_back(&screen, ffi_optional_timeout_ms(timeout_ms));
    }));
    return explained.map_or(std::ptr::null_mut(), |explanation| Box::into_raw(Box::new(explanation)));
}"#,
    },
    HostWrapper {
        name: "flight_free_headless_host_explanation",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases an owned headless host explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_headless_host_explanation(ptr: *mut flight_host_headless::HeadlessHostExplanation) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)); }
    }
}"#,
    },
    HostWrapper {
        name: "flight_free_headless_host_options",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases owned headless host options. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_headless_host_options(ptr: *mut flight_host_headless::HeadlessHostOptions) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)); }
    }
}"#,
    },
    HostWrapper {
        name: "flight_free_headless_read_back_explanation",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases an owned headless read-back explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_headless_read_back_explanation(ptr: *mut flight_host_headless::HeadlessReadBackExplanation) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)); }
    }
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_adapter_backend",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the backend name of the adapter the host opened (vulkan, metal or dx12), or NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_adapter_backend(host: *mut FfiHeadlessHostHandle) -> *mut std::ffi::c_char {
    let name = ffi_with_headless_host(host, |registry, token| flight_host_headless::get_headless_host_adapter_backend(&registry.hosts[&token].host).to_string());
    return name.map_or(std::ptr::null_mut(), |name| ffi_owned_c_string(&name));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_adapter_name",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the name the driver reports for the adapter the host opened, or NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_adapter_name(host: *mut FfiHeadlessHostHandle) -> *mut std::ffi::c_char {
    let name = ffi_with_headless_host(host, |registry, token| flight_host_headless::get_headless_host_adapter_name(&registry.hosts[&token].host).to_string());
    return name.map_or(std::ptr::null_mut(), |name| ffi_owned_c_string(&name));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_explanation_adapter_backend",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the backend of the adapter the explained creation chose (empty when none was chosen), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_explanation_adapter_backend(ptr: *const flight_host_headless::HeadlessHostExplanation) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| ffi_owned_c_string(&explanation.adapter_backend));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_explanation_adapter_name",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the name of the adapter the explained creation chose (empty when none was chosen), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_explanation_adapter_name(ptr: *const flight_host_headless::HeadlessHostExplanation) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| ffi_owned_c_string(&explanation.adapter_name));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_explanation_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the platform's own words for a failed device request (empty otherwise), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_explanation_message(ptr: *const flight_host_headless::HeadlessHostExplanation) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| ffi_owned_c_string(&explanation.message));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_explanation_reason",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns why the explained creation would fail: 0 Ready, 1 NoAdapter, 2 SoftwareAdapterRejected, 3 DeviceRequestFailed; NULL returns NoAdapter."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_explanation_reason(ptr: *const flight_host_headless::HeadlessHostExplanation) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(flight_host_headless::HeadlessHostExplanationReason::NoAdapter, |explanation| explanation.reason) as u32;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_options_allow_dx12",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the options allow a DirectX 12 adapter."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_options_allow_dx12(ptr: *const flight_host_headless::HeadlessHostOptions) -> bool {
    return unsafe { &*ptr }.allow_dx12;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_options_allow_metal",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the options allow a Metal adapter."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_options_allow_metal(ptr: *const flight_host_headless::HeadlessHostOptions) -> bool {
    return unsafe { &*ptr }.allow_metal;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_options_allow_software_adapter",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the options accept a CPU (software) adapter such as Mesa lavapipe when no hardware adapter is available."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_options_allow_software_adapter(ptr: *const flight_host_headless::HeadlessHostOptions) -> bool {
    return unsafe { &*ptr }.allow_software_adapter;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_options_allow_vulkan",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the options allow a Vulkan adapter."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_options_allow_vulkan(ptr: *const flight_host_headless::HeadlessHostOptions) -> bool {
    return unsafe { &*ptr }.allow_vulkan;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_options_power_preference",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the hardware adapter preference: 0 None, 1 LowPower, 2 HighPerformance."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_options_power_preference(ptr: *const flight_host_headless::HeadlessHostOptions) -> u32 {
    return unsafe { &*ptr }.power_preference as u32;
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_wgpu_capability",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Lends the host's wgpu capability: acquisition resolves at once with the host's own device, and surface attachment configures a surface from flight_create_headless_host_surface. Every lent handle is a registry token, never a pointer: the SDK functions that take it resolve it to the carrier the live host still holds, and after flight_destroy_headless_host, or for a forged, stale or other-family handle, they return their failure value without reading it. Returns NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_wgpu_capability(host: *mut FfiHeadlessHostHandle) -> *const flight_sdk::HostWgpuCapability {
    let lent = ffi_with_headless_host(host, |registry, token| registry.hosts[&token].capability);
    return lent.map_or(std::ptr::null(), std::ptr::without_provenance);
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_host_wgpu_device",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Lends the host's device, the carrier the SDK's render-state and screen-target functions take. Every lent handle is a registry token, never a pointer: the SDK functions that take it resolve it to the carrier the live host still holds, and after flight_destroy_headless_host, or for a forged, stale or other-family handle, they return their failure value without reading it. Returns NULL for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_host_wgpu_device(host: *mut FfiHeadlessHostHandle) -> *const flight_sdk::WgpuDevice {
    let lent = ffi_with_headless_host(host, |registry, token| registry.hosts[&token].device);
    return lent.map_or(std::ptr::null(), std::ptr::without_provenance);
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_read_back_explanation_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned copy of the SDK's own words for a failed map (empty otherwise), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_read_back_explanation_message(ptr: *const flight_host_headless::HeadlessReadBackExplanation) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| ffi_owned_c_string(&explanation.message));
}"#,
    },
    HostWrapper {
        name: "flight_get_headless_read_back_explanation_reason",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns why the explained read-back would fail: 0 Ready, 1 CaptureNotEnabled, 2 NoCapturedFrame, 3 MapFailed; NULL returns CaptureNotEnabled."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_headless_read_back_explanation_reason(ptr: *const flight_host_headless::HeadlessReadBackExplanation) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(flight_host_headless::HeadlessReadBackExplanationReason::CaptureNotEnabled, |explanation| explanation.reason) as u32;
}"#,
    },
    HostWrapper {
        name: "flight_is_headless_host_destroyed",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether host no longer names a live host: true after flight_destroy_headless_host, and for NULL, unknown or foreign handles. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_headless_host_destroyed(host: *mut FfiHeadlessHostHandle) -> bool {
    return ffi_with_headless_host(host, |registry, token| flight_host_headless::is_headless_host_destroyed(&registry.hosts[&token].host)).unwrap_or(true);
}"#,
    },
    HostWrapper {
        name: "flight_is_headless_host_software_adapter",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the host opened a CPU (software) adapter, whose rasterization may differ from hardware within a pixel comparison's tolerance; false for a destroyed, unknown or foreign host. Headless host calls may come from any thread: one registry lock serializes them, and read-back blocks only its caller. A Rust panic inside the host is contained and returns the call's failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_headless_host_software_adapter(host: *mut FfiHeadlessHostHandle) -> bool {
    return ffi_with_headless_host(host, |registry, token| flight_host_headless::is_headless_host_software_adapter(&registry.hosts[&token].host)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_headless_host_options_allow_dx12",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets whether the options allow a DirectX 12 adapter and returns the value set."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_headless_host_options_allow_dx12(ptr: *mut flight_host_headless::HeadlessHostOptions, value: bool) -> bool {
    unsafe { &mut *ptr }.allow_dx12 = value;
    return value;
}"#,
    },
    HostWrapper {
        name: "flight_set_headless_host_options_allow_metal",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets whether the options allow a Metal adapter and returns the value set."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_headless_host_options_allow_metal(ptr: *mut flight_host_headless::HeadlessHostOptions, value: bool) -> bool {
    unsafe { &mut *ptr }.allow_metal = value;
    return value;
}"#,
    },
    HostWrapper {
        name: "flight_set_headless_host_options_allow_software_adapter",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets whether the options accept a CPU (software) adapter and returns the value set."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_headless_host_options_allow_software_adapter(ptr: *mut flight_host_headless::HeadlessHostOptions, value: bool) -> bool {
    unsafe { &mut *ptr }.allow_software_adapter = value;
    return value;
}"#,
    },
    HostWrapper {
        name: "flight_set_headless_host_options_allow_vulkan",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets whether the options allow a Vulkan adapter and returns the value set."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_headless_host_options_allow_vulkan(ptr: *mut flight_host_headless::HeadlessHostOptions, value: bool) -> bool {
    unsafe { &mut *ptr }.allow_vulkan = value;
    return value;
}"#,
    },
    HostWrapper {
        name: "flight_set_headless_host_options_power_preference",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets the hardware adapter preference (0 None, 1 LowPower, 2 HighPerformance) and returns the preference the options now hold; any other value leaves it unchanged."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_headless_host_options_power_preference(ptr: *mut flight_host_headless::HeadlessHostOptions, value: u32) -> u32 {
    let options = unsafe { &mut *ptr };
    options.power_preference = match value {
        0 => flight_host_headless::HeadlessHostPowerPreference::None,
        1 => flight_host_headless::HeadlessHostPowerPreference::LowPower,
        2 => flight_host_headless::HeadlessHostPowerPreference::HighPerformance,
        _ => options.power_preference,
    };
    return options.power_preference as u32;
}"#,
    },
];

/// The GL carriers the SDL GL host section lends as tokens: the Rust type a generated wrapper
/// names, its resolver, its family tag constant and its free function.
pub const SDL_GL_TOKEN_CARRIERS: &[(&str, &str, &str, &str)] = &[
    (
        "flight_sdk::GlRenderState",
        "ffi_resolve_sdl_gl_render_state",
        "FFI_SDL_GL_RENDER_STATE_TOKEN_TAG",
        "flight_free_gl_render_state",
    ),
    (
        "flight_sdk::GlTextureRenderTarget",
        "ffi_resolve_sdl_gl_texture_render_target",
        "FFI_SDL_GL_TEXTURE_RENDER_TARGET_TOKEN_TAG",
        "flight_free_gl_texture_render_target",
    ),
    (
        "flight_sdk::GlScreenRenderTarget",
        "ffi_resolve_sdl_gl_screen_render_target",
        "FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG",
        "flight_free_gl_screen_render_target",
    ),
    (
        "flight_sdk::GlCubeRenderTarget",
        "ffi_resolve_sdl_gl_cube_render_target",
        "FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG",
        "flight_free_gl_cube_render_target",
    ),
    (
        "flight_sdk::GlRenderPass",
        "ffi_resolve_sdl_gl_render_pass",
        "FFI_SDL_GL_RENDER_PASS_TOKEN_TAG",
        "flight_free_gl_render_pass",
    ),
    (
        "flight_sdk::GlRenderViewResources",
        "ffi_resolve_sdl_gl_render_view_resources",
        "FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG",
        "flight_free_gl_render_view_resources",
    ),
    (
        "flight_sdk::GlEffectState",
        "ffi_resolve_sdl_gl_effect_state",
        "FFI_SDL_GL_EFFECT_STATE_TOKEN_TAG",
        "flight_free_gl_effect_state",
    ),
    (
        "flight_sdk::GlRenderTexturePool",
        "ffi_resolve_sdl_gl_render_texture_pool",
        "FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG",
        "flight_free_gl_render_texture_pool",
    ),
    (
        "flight_sdk::GlShapeRendererData",
        "ffi_resolve_sdl_gl_shape_renderer_data",
        "FFI_SDL_GL_SHAPE_RENDERER_DATA_TOKEN_TAG",
        "flight_free_gl_shape_renderer_data",
    ),
    (
        "flight_sdk::GlCustomBuffer",
        "ffi_resolve_sdl_gl_custom_buffer",
        "FFI_SDL_GL_CUSTOM_BUFFER_TOKEN_TAG",
        "flight_free_gl_custom_buffer",
    ),
    (
        "flight_sdk::GlCustomShaderProgram",
        "ffi_resolve_sdl_gl_custom_shader_program",
        "FFI_SDL_GL_CUSTOM_SHADER_PROGRAM_TOKEN_TAG",
        "flight_free_gl_custom_shader_program",
    ),
    (
        "flight_sdk::GlCustomSampler",
        "ffi_resolve_sdl_gl_custom_sampler",
        "FFI_SDL_GL_CUSTOM_SAMPLER_TOKEN_TAG",
        "flight_free_gl_custom_sampler",
    ),
    (
        "flight_sdk::GlCustomTexture",
        "ffi_resolve_sdl_gl_custom_texture",
        "FFI_SDL_GL_CUSTOM_TEXTURE_TOKEN_TAG",
        "flight_free_gl_custom_texture",
    ),
    (
        "flight_sdk::GlCustomTextureView",
        "ffi_resolve_sdl_gl_custom_texture_view",
        "FFI_SDL_GL_CUSTOM_TEXTURE_VIEW_TOKEN_TAG",
        "flight_free_gl_custom_texture_view",
    ),
    (
        "flight_sdk::GlCustomRenderPipeline",
        "ffi_resolve_sdl_gl_custom_render_pipeline",
        "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_TOKEN_TAG",
        "flight_free_gl_custom_render_pipeline",
    ),
    (
        "flight_sdk::GlCustomRenderPipelineDescriptor",
        "ffi_resolve_sdl_gl_custom_render_pipeline_descriptor",
        "FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_DESCRIPTOR_TOKEN_TAG",
        "flight_free_gl_custom_render_pipeline_descriptor",
    ),
];

/// Caller GL records that cross only inside an SDL GL token: a pipeline descriptor and the layouts,
/// blend components and stencil faces it holds. Their fields stay Rust-side, built through the descriptor's
/// append and set calls, so no field accessor ever reads a token as a pointer.
pub const SDL_GL_TOKEN_ONLY_RECORDS: &[&str] = &[
    "GlCustomBlendComponent",
    "GlCustomBlendState",
    "GlCustomDrawRange",
    "GlCustomIndexedDrawRange",
    "GlCustomRenderPipelineDescriptor",
    "GlCustomStencilFaceState",
    "GlCustomVertexAttribute",
    "GlCustomVertexBufferLayout",
];

const SDL_GL_PROXIES_CAST: &str = "as *mut flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>)";

/// The header contract every SDK wrapper that takes a GL carrier carries once the SDL GL host
/// section is built in.
pub const SDL_GL_TOKEN_CONTRACT: &str = "GL render states, targets, passes and the other GL objects are handles the SDL GL host section lends, never pointers: each is resolved against this thread's host registry before use, and a NULL, forged, stale, other-family, other-thread or destroyed handle, or one whose host's GL context is not current, returns the failure value without being read or reaching GL. A state and a pass passed together must be the state and its open pass.";

/// Rewrites every generated SDK wrapper that takes, returns or frees a GL carrier so it holds
/// tokens only: parameters resolve against the host registry (a NULL one only where the wrapper
/// already accepts NULL), an owned GL return is lent through the host of the wrapper's first GL
/// input, and a GL free releases the registry entry. Returns the rewritten source and the names of
/// the rewritten wrappers.
pub fn guard_sdl_gl_token_carriers(generated: &str) -> (String, Vec<String>) {
    let mut out = String::with_capacity(generated.len());
    let mut guarded = Vec::new();
    let mut rest = generated;
    let marker = "pub unsafe extern \"C\" fn ";
    let line_marker = format!("\n{marker}");
    while let Some(at) = rest.find(&line_marker).map(|index| index + 1) {
        let (before, from) = rest.split_at(at);
        let end = from.find("\n}\n").map_or(from.len(), |index| index + 3);
        let (wrapper, after) = from.split_at(end);
        rest = after;
        out.push_str(before);
        let signature = wrapper.lines().next().unwrap_or_default();
        let (Some(open), Some(close)) = (signature.find('('), signature.rfind(')')) else {
            out.push_str(wrapper);
            continue;
        };
        let name = signature[marker.len()..open].to_string();
        let params: Vec<(String, String)> = signature[open + 1..close]
            .split(", ")
            .filter_map(|param| param.split_once(": "))
            .map(|(param, ty)| return (param.to_string(), ty.to_string()))
            .collect();
        let returns = signature[close + 1..]
            .trim()
            .trim_end_matches('{')
            .trim()
            .to_string();
        let free = SDL_GL_TOKEN_CARRIERS
            .iter()
            .find(|(_, _, _, free)| return *free == name);
        if let Some((_, _, tag, _)) = free {
            let param = &params[0].0;
            out.push_str(&format!(
                "{signature}\n    ffi_release_sdl_gl_object({param}.addr(), {tag});\n}}\n"
            ));
            guarded.push(name);
            continue;
        }
        let mut carriers: Vec<(String, &str, &str)> = params
            .iter()
            .filter_map(|(param, ty)| {
                let bare = ty.trim_start_matches("*mut ").trim_start_matches("*const ");
                return SDL_GL_TOKEN_CARRIERS
                    .iter()
                    .find(|(carrier, _, _, _)| return *carrier == bare)
                    .map(|(carrier, resolver, _, _)| return (param.clone(), *carrier, *resolver));
            })
            .collect();
        let proxies: Vec<String> = params
            .iter()
            .filter(|(param, ty)| {
                return ty == "*mut std::ffi::c_void"
                    && wrapper.contains(&format!("({param} {SDL_GL_PROXIES_CAST}"));
            })
            .map(|(param, _)| return param.clone())
            .collect();
        for param in &proxies {
            carriers.push((
                param.clone(),
                "flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>",
                "ffi_resolve_sdl_gl_scene_2d_render_proxies",
            ));
        }
        let returned = SDL_GL_TOKEN_CARRIERS.iter().find(|(carrier, _, _, _)| {
            return returns == format!("-> *mut {carrier}")
                || returns == format!("-> *const {carrier}");
        });
        if carriers.is_empty() && returned.is_none() {
            out.push_str(wrapper);
            continue;
        }
        let failure = match returns.strip_prefix("-> ").map(str::trim) {
            None => "return;".to_string(),
            Some("bool") => "return false;".to_string(),
            Some(ty) if ty.starts_with("*mut ") => "return std::ptr::null_mut();".to_string(),
            Some(ty) if ty.starts_with("*const ") => "return std::ptr::null();".to_string(),
            Some(_) => "return Default::default();".to_string(),
        };
        let state = carriers
            .iter()
            .find(|(_, carrier, _)| return *carrier == "flight_sdk::GlRenderState");
        let pass = carriers
            .iter()
            .find(|(_, carrier, _)| return *carrier == "flight_sdk::GlRenderPass");
        let paired_render_call = state.zip(pass);
        let mut lines: Vec<String> = wrapper.lines().map(str::to_string).collect();
        let mut body = lines.split_off(1).join("\n");
        let mut prelude = Vec::new();
        if let Some(((state, _, _), (pass, _, _))) = paired_render_call {
            prelude.push(format!(
                "    let Some((ffi_gl_{}, ffi_gl_{})) = ffi_resolve_sdl_gl_render_call({state}, {pass}) else {{ {failure} }};",
                state.trim_start_matches('_'),
                pass.trim_start_matches('_'),
            ));
        }
        for (param, carrier, resolver) in &carriers {
            // A carrier taken by value ends its token: the value moves out of the host registry.
            let consumed = format!("Some(*unsafe {{ Box::from_raw({param}) }})");
            if body.contains(&consumed) {
                let tag = SDL_GL_TOKEN_CARRIERS
                    .iter()
                    .find(|(known, _, _, _)| return known == carrier)
                    .map(|(_, _, tag, _)| return *tag)
                    .expect("a consumed GL carrier has a token family");
                body = body.replace(
                    &consumed,
                    &format!("ffi_take_sdl_gl_value::<{carrier}>({param}.addr(), {tag})"),
                );
                continue;
            }
            let local = format!("ffi_gl_{}", param.trim_start_matches('_'));
            let nullable = body.contains(&format!("{param}.is_null()"));
            let resolved_by_pair = paired_render_call
                .is_some_and(|((state, _, _), (pass, _, _))| param == state || param == pass);
            if resolved_by_pair {
                // The paired resolver admits an exact callback-scoped pass while ordinary state
                // and pass resolution stays refused for every other wrapper during the callback.
            } else if nullable {
                prelude.push(format!(
                    "    let {local}: *mut {carrier} = if {param}.is_null() {{ std::ptr::null_mut() }} else {{ match {resolver}({param}) {{ Some(resolved) => resolved, None => {{ {failure} }} }} }};"
                ));
            } else {
                prelude.push(format!(
                    "    let Some({local}) = {resolver}({param}) else {{ {failure} }};"
                ));
            }
            for (from, to) in [
                (
                    format!("unsafe {{ &mut *({param} {SDL_GL_PROXIES_CAST} }}"),
                    format!("unsafe {{ &mut *{local} }}"),
                ),
                (
                    format!("unsafe {{ &mut *{param} }}"),
                    format!("unsafe {{ &mut *{local} }}"),
                ),
                (
                    format!("unsafe {{ &*{param} }}"),
                    format!("unsafe {{ &*{local} }}"),
                ),
            ] {
                body = body.replace(&from, &to);
            }
            assert!(
                !body.contains(&format!("*{param} "))
                    && !body.contains(&format!("*{param})"))
                    && !body.contains(&format!("*({param} ")),
                "{name}: the GL carrier {param} is still dereferenced as a pointer after token resolution"
            );
        }
        if let Some((_, _, tag, _)) = returned {
            let Some((owner, _, _)) = carriers.first() else {
                panic!(
                    "{name} returns a GL carrier but takes none to lend it through; lower it in the SDL GL host section"
                );
            };
            prelude.push(format!("    let Some(ffi_gl_owner) = ffi_get_sdl_gl_object_host({owner}.addr()) else {{ {failure} }};"));
            assert!(
                body.contains("Box::into_raw(Box::new("),
                "{name} returns a GL carrier through an unexpected shape"
            );
            body = lend_boxed_gl_returns(&body, tag);
            assert!(
                !body.contains("Box::into_raw(Box::new("),
                "{name}: an owned GL return must be lent, not boxed"
            );
        }
        lines.extend(prelude);
        lines.push(body);
        let attribute = "#[unsafe(no_mangle)]\n";
        if out.ends_with(attribute) {
            out.truncate(out.len() - attribute.len());
            out.push_str(&format!(
                "#[doc = \"flight-ffi contract|{SDL_GL_TOKEN_CONTRACT}\"]\n"
            ));
            out.push_str(attribute);
        }
        out.push_str(&lines.join("\n"));
        if wrapper.ends_with('\n') {
            out.push('\n');
        }
        guarded.push(name);
    }
    out.push_str(rest);
    return (out, guarded);
}

// Replaces every `Box::into_raw(Box::new(<value>))` in `body` with a loan of `<value>` through
// `ffi_gl_owner` as a token of `tag`.
fn lend_boxed_gl_returns(body: &str, tag: &str) -> String {
    let opener = "Box::into_raw(Box::new(";
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = rest.find(opener) {
        out.push_str(&rest[..start]);
        let inner_start = start + opener.len();
        let mut depth = 2;
        let mut inner_end = inner_start;
        for (offset, c) in rest[inner_start..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 1 {
                        inner_end = inner_start + offset;
                    }
                    if depth == 0 {
                        out.push_str(&format!(
                            "std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(ffi_gl_owner, {tag}, {}))",
                            &rest[inner_start..inner_end]
                        ));
                        rest = &rest[inner_start + offset + 1..];
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    out.push_str(rest);
    return out;
}

const SDL_GL_SUPPORT_TEMPLATE: &str = r##"// native host: flight-host-sdl (GL)
//
// The SDL GL compatibility host is a direct owner composed from the explicit SDL event-loop and
// native-window owners. Only the GL objects made through that host remain registry tokens in
// creator-thread storage, because the GL context and every object built over it are bound to that
// thread. A token used on any other thread finds no live GL object and is refused before anything
// is read or any GL call is made, and so is a forged, stale, NULL, other-family, other-host or
// destroyed one. GL calls also require the host's context to be current on the calling thread.

// The copied effect operation handles a GL effect pass applies.
fn ffi_gl_effect_operations(
    values: &[FfiEffectOperationValue],
) -> Vec<flight_sdk::EffectOperation> {
    return values
        .iter()
        .cloned()
        .map(|value| match value {
            FfiEffectOperationValue::Adjustment(value) => {
                flight_sdk::EffectOperation::Adjustment(value)
            }
            FfiEffectOperationValue::Effect(value) => flight_sdk::EffectOperation::Effect(value),
        })
        .collect();
}

/// The opaque GL context owner C holds. Its pointer value is a tagged direct owner or SDL token.
pub struct FfiGlContextHandle {
    _token_only: [u8; 0],
}

const FFI_CALLER_GL_MAGIC: u64 = 0x464C_474C_4341_4C31;
const FFI_CALLER_GL_OBJECT_MAGIC: u64 = 0x464C_474C_4F42_4A31;

// A caller-current GL owner is an aligned direct handle, not an entry in the creator-thread SDL
// GL-object registry. Every Flight object it lends is another aligned allocation linked back to
// this owner; the SDL compatibility registry is never the ownership authority for caller-current
// GL.
#[repr(C, align(256))]
struct FfiCallerGlContextOwner {
    magic: u64,
    created_thread: std::thread::ThreadId,
    entry: std::cell::RefCell<Option<FfiSdlGlHostEntry>>,
    callback_active: std::cell::Cell<bool>,
    scoped_pass: std::cell::RefCell<Option<FfiSdlGlScopedPassEntry>>,
}

/// SDL composes its window owner with the same context handle the standalone GL layer uses.
pub type FfiSdlGlHostHandle = FfiGlContextHandle;

/// A borrowed native GL texture name. Never allocated: a pointer of this type is a registry token.
pub struct FfiGlTextureHandle {
    _token_only: [u8; 0],
}

/// The owned shared-texture list passed to one GL texture-pool callback.
pub struct FfiGlRenderTextureLeaseList {
    textures: Vec<flight_sdk::Ref<flight_sdk::Texture2D>>,
}

/// The caller-authored descriptor list consumed by one GL texture-pool bracket.
pub struct FfiGlRenderTextureDescriptorList {
    descriptors: Vec<flight_sdk::RenderTargetDescriptor>,
}

// A native texture name and the live GL object that owns it. The token never owns or deletes the
// GL texture; resolving it requires both this entry and its owner to remain live on the same host.
#[derive(Clone, Copy)]
struct FfiSdlGlNativeTexture {
    texture: glow::NativeTexture,
    owner: usize,
}

// The native owner beneath one GL context state. A caller owner keeps its native context outside
// Flight and promises that exact context is current for every operation. SDL can prove the same
// precondition from its owned context.
enum FfiGlContextOrigin {
    Caller(flight_sdk::GlContextOwner),
    #[cfg(feature = "host-sdl")]
    Sdl {
        context: flight_host_sdl::SdlHostGlContext,
        window: *mut FfiNativeWindowHandle,
    },
}

// One live GL context owner: the Rust context owner beneath it, a shared handle to its context
// state, and the GL objects lent through it in creation order.
struct FfiSdlGlHostEntry {
    context_state: std::rc::Rc<flight_sdk::GlContextState>,
    origin: FfiGlContextOrigin,
    objects: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiSdlGlPassKind {
    Render,
    Effect,
    CubeFace,
}

// One GL object lent through a host. The value is boxed once, so its address is stable for as
// long as the entry lives; a render state also records its open pass, and a pass its state.
struct FfiSdlGlObjectEntry {
    tag: usize,
    host: usize,
    value: Box<dyn std::any::Any>,
    open_pass: usize,
    pass_state: usize,
    pass_owner: usize,
    pass_kind: FfiSdlGlPassKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FfiSdlGlScopedPassEntry {
    host: usize,
    state_token: usize,
    pass_token: usize,
    state: *mut flight_sdk::GlRenderState,
    pass: *mut flight_sdk::GlRenderPass,
}

// Caller-current GL objects are direct allocations linked to their direct context owner. Their
// public handles carry one direct-object family tag; `entry.tag` retains the concrete GL family.
#[repr(C, align(256))]
struct FfiCallerGlObjectOwner {
    magic: u64,
    created_thread: std::thread::ThreadId,
    host: *mut FfiCallerGlContextOwner,
    entry: std::cell::RefCell<Option<FfiSdlGlObjectEntry>>,
}

#[derive(Default)]
struct FfiSdlGlRegistry {
    hosts: std::collections::BTreeMap<usize, FfiSdlGlHostEntry>,
    objects: std::collections::BTreeMap<usize, FfiSdlGlObjectEntry>,
}

thread_local! {
    static FFI_SDL_GL: std::cell::RefCell<FfiSdlGlRegistry> = std::cell::RefCell::new(FfiSdlGlRegistry::default());
    static FFI_SDL_WINDOW_FAILURE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    static FFI_SDL_GL_CALLBACK_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FFI_SDL_GL_SCOPED_PASS: std::cell::RefCell<Option<FfiSdlGlScopedPassEntry>> = const { std::cell::RefCell::new(None) };
}

fn ffi_caller_gl_owner(token: usize) -> Option<*mut FfiCallerGlContextOwner> {
    let pointer = ffi_resolve_direct_handle::<FfiCallerGlContextOwner>(
        token,
        FFI_CALLER_GL_CONTEXT_TOKEN_TAG,
    )?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic != FFI_CALLER_GL_MAGIC
        || owner.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_is_caller_gl_context(token: usize) -> bool {
    return ffi_caller_gl_owner(token)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .is_some_and(|owner| owner.entry.try_borrow().is_ok_and(|entry| entry.is_some()));
}

fn ffi_caller_gl_object_pointer(token: usize) -> Option<*mut FfiCallerGlObjectOwner> {
    let pointer = ffi_resolve_direct_handle::<FfiCallerGlObjectOwner>(
        token,
        FFI_CALLER_GL_OBJECT_TOKEN_TAG,
    )?;
    let object = unsafe { pointer.as_ref() }?;
    if object.magic != FFI_CALLER_GL_OBJECT_MAGIC
        || object.created_thread != std::thread::current().id()
    {
        return None;
    }
    let host = unsafe { object.host.as_ref() }?;
    if host.magic != FFI_CALLER_GL_MAGIC
        || host.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_caller_gl_object(
    token: usize,
    tag: usize,
) -> Option<*mut FfiCallerGlObjectOwner> {
    let pointer = ffi_caller_gl_object_pointer(token)?;
    let object = unsafe { pointer.as_ref() }?;
    let host = unsafe { object.host.as_ref() }?;
    if host.entry.try_borrow().ok()?.is_none()
        || object
            .entry
            .try_borrow()
            .ok()?
            .as_ref()
            .is_none_or(|entry| entry.tag != tag)
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_with_sdl_gl_object_entry<R>(
    token: usize,
    body: impl FnOnce(&mut FfiSdlGlObjectEntry) -> R,
) -> Option<R> {
    if let Some(pointer) = ffi_caller_gl_object_pointer(token) {
        let object = unsafe { pointer.as_ref() }?;
        let host = unsafe { object.host.as_ref() }?;
        if host.callback_active.get() || host.entry.try_borrow().ok()?.is_none() {
            return None;
        }
        let mut entry = object.entry.try_borrow_mut().ok()?;
        return entry.as_mut().map(body);
    }
    return ffi_with_sdl_gl_registry(|registry| registry.objects.get_mut(&token).map(body))
        .flatten();
}

// Foreign GL draw and release callbacks cannot re-enter their GL owner while the SDK holds the
// state's unique borrow. Caller-current owners keep this state directly; SDL compatibility keeps
// only its GL-object state in the creator-thread TLS bracket.
struct FfiSdlGlCallbackScope {
    caller: Option<*mut FfiCallerGlContextOwner>,
}
impl FfiSdlGlCallbackScope {
    fn enter(host: usize) -> Option<Self> {
        if let Some(pointer) = ffi_caller_gl_owner(host) {
            let owner = unsafe { pointer.as_ref() }?;
            if owner
                .scoped_pass
                .try_borrow()
                .map_or(true, |scope| scope.is_some())
            {
                return None;
            }
        } else if FFI_SDL_GL_SCOPED_PASS
            .try_with(|scope| return scope.borrow().is_some())
            .unwrap_or(true)
        {
            return None;
        }
        return Self::enter_during_draw(host);
    }

    fn enter_during_draw(host: usize) -> Option<Self> {
        if let Some(pointer) = ffi_caller_gl_owner(host) {
            let owner = unsafe { pointer.as_ref() }?;
            return (!owner.callback_active.replace(true)).then_some(Self {
                caller: Some(pointer),
            });
        }
        let entered = FFI_SDL_GL_CALLBACK_ACTIVE
            .try_with(|active| return !active.replace(true))
            .ok()?;
        return entered.then_some(Self { caller: None });
    }
}

struct FfiSdlGlCustomRenderer {
    host: usize,
    callback: extern "C" fn(*mut std::ffi::c_void),
    ctx: usize,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
}

impl FfiSdlGlCustomRenderer {
    fn draw(&self) {
        if let Some(_scope) = FfiSdlGlCallbackScope::enter_during_draw(self.host) {
            (self.callback)(self.ctx as *mut std::ffi::c_void);
        }
    }
}

impl Drop for FfiSdlGlCustomRenderer {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            let _scope = FfiSdlGlCallbackScope::enter_during_draw(self.host);
            release(self.ctx as *mut std::ffi::c_void);
        }
    }
}

// A render-texture callback receives one pass token that is valid only while its SDK pass is
// alive. Ordinary state and pass resolvers refuse the callback; only a wrapper taking the exact
// pair can recover these pointers through ffi_resolve_sdl_gl_render_call. The token is never put
// in the owned-object registry, so end and free cannot consume or outlive the SDK-owned pass.
struct FfiSdlGlScopedPassScope {
    entry: FfiSdlGlScopedPassEntry,
    caller: Option<*mut FfiCallerGlContextOwner>,
    closed: bool,
}
impl FfiSdlGlScopedPassScope {
    fn enter(
        host: usize,
        state_token: usize,
        state: *mut flight_sdk::GlRenderState,
        pass: *mut flight_sdk::GlRenderPass,
    ) -> Option<Self> {
        let caller = ffi_caller_gl_owner(host);
        if let Some(pointer) = caller {
            let owner = unsafe { pointer.as_ref() }?;
            if owner.callback_active.get()
                || owner
                    .scoped_pass
                    .try_borrow()
                    .map_or(true, |scope| scope.is_some())
            {
                return None;
            }
        } else if FFI_SDL_GL_CALLBACK_ACTIVE
            .try_with(std::cell::Cell::get)
            .unwrap_or(true)
            || FFI_SDL_GL_SCOPED_PASS
                .try_with(|scope| return scope.borrow().is_some())
                .unwrap_or(true)
        {
            return None;
        }
        let pass_token = ffi_mint_registry_token(FFI_SDL_GL_RENDER_PASS_TOKEN_TAG)?;
        if !ffi_is_gl_host_ready(host) {
            return None;
        }
        let registered = ffi_with_sdl_gl_object_entry(state_token, |entry| {
            if entry.tag != FFI_SDL_GL_RENDER_STATE_TOKEN_TAG
                || entry.host != host
                || entry.open_pass != 0
            {
                return false;
            }
            entry.open_pass = pass_token;
            return true;
        }) == Some(true);
        if !registered {
            return None;
        }
        let entry = FfiSdlGlScopedPassEntry {
            host,
            state_token,
            pass_token,
            state,
            pass,
        };
        let installed = if let Some(pointer) = caller {
            let owner = unsafe { pointer.as_ref() }?;
            owner.scoped_pass.try_borrow_mut().map_or(false, |mut scope| {
                if scope.is_some() {
                    return false;
                }
                *scope = Some(entry);
                return true;
            })
        } else {
            FFI_SDL_GL_SCOPED_PASS.try_with(|scope| {
                let mut scope = scope.borrow_mut();
                if scope.is_some() {
                    return false;
                }
                *scope = Some(entry);
                return true;
            })
            .unwrap_or(false)
        };
        if !installed {
            let _ = ffi_with_sdl_gl_object_entry(state_token, |state| {
                if state.open_pass == pass_token {
                    state.open_pass = 0;
                }
            });
            return None;
        }
        return Some(Self {
            entry,
            caller,
            closed: false,
        });
    }

    fn pass_token(&self) -> usize {
        return self.entry.pass_token;
    }

    fn close(mut self) -> bool {
        let closed = self.finish();
        self.closed = true;
        return closed;
    }

    fn finish(&self) -> bool {
        let removed = if let Some(pointer) = self.caller {
            let Some(owner) = (unsafe { pointer.as_ref() }) else {
                return false;
            };
            owner.scoped_pass.try_borrow_mut().map_or(false, |mut scope| {
                if *scope != Some(self.entry) {
                    return false;
                }
                *scope = None;
                return true;
            })
        } else {
            FFI_SDL_GL_SCOPED_PASS.try_with(|scope| {
                let mut scope = scope.borrow_mut();
                if *scope != Some(self.entry) {
                    return false;
                }
                *scope = None;
                return true;
            })
            .unwrap_or(false)
        };
        if !removed {
            return false;
        }
        return ffi_with_sdl_gl_object_entry(self.entry.state_token, |state| {
            if state.open_pass != self.entry.pass_token {
                return false;
            }
            state.open_pass = 0;
            return true;
        }) == Some(true);
    }
}
impl Drop for FfiSdlGlScopedPassScope {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.finish();
        }
    }
}
impl Drop for FfiSdlGlCallbackScope {
    fn drop(&mut self) {
        if let Some(pointer) = self.caller
            && let Some(owner) = unsafe { pointer.as_ref() }
        {
            owner.callback_active.set(false);
        } else {
            let _ = FFI_SDL_GL_CALLBACK_ACTIVE.try_with(|active| active.set(false));
        }
    }
}

// Runs `body` with this thread's registry. `None` when the registry is unavailable: the thread is
// shutting down, a wrapper re-entered the registry, or a scoped foreign GL callback is active.
fn ffi_with_sdl_gl_registry<R>(body: impl FnOnce(&mut FfiSdlGlRegistry) -> R) -> Option<R> {
    if FFI_SDL_GL_CALLBACK_ACTIVE
        .try_with(std::cell::Cell::get)
        .unwrap_or(true)
    {
        return None;
    }
    return FFI_SDL_GL
        .try_with(|registry| return registry.try_borrow_mut().ok().map(|mut registry| return body(&mut registry)))
        .ok()
        .flatten();
}

fn ffi_record_sdl_gl_failure(message: String) {
    let _ = FFI_SDL_WINDOW_FAILURE.try_with(|failure| *failure.borrow_mut() = Some(message));
}

// The live host a token names on this thread, with its context current; `None` otherwise.
fn ffi_is_sdl_gl_host_ready(registry: &FfiSdlGlRegistry, host: usize) -> bool {
    if ffi_is_registry_token(host, FFI_CALLER_GL_CONTEXT_TOKEN_TAG) {
        return ffi_is_caller_gl_context(host);
    }
    return registry
        .hosts
        .get(&host)
        .is_some_and(|entry| match &entry.origin {
            FfiGlContextOrigin::Caller(_) => true,
            #[cfg(feature = "host-sdl")]
            FfiGlContextOrigin::Sdl { window, .. } =>
                ffi_with_sdl_native_window_host(*window, |host| {
                    flight_host_sdl::is_sdl_host_gl_context_current(host)
                }) == Some(true),
        });
}

fn ffi_is_gl_host_ready(host: usize) -> bool {
    if ffi_is_registry_token(host, FFI_CALLER_GL_CONTEXT_TOKEN_TAG) {
        return ffi_is_caller_gl_context(host);
    }
    return ffi_with_sdl_gl_registry(|registry| ffi_is_sdl_gl_host_ready(registry, host))
        == Some(true);
}

#[cfg(feature = "host-sdl")]
fn ffi_with_sdl_gl_host<R>(
    entry: &FfiSdlGlHostEntry,
    body: impl FnOnce(&flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    return match &entry.origin {
        FfiGlContextOrigin::Caller(_) => None,
        FfiGlContextOrigin::Sdl { window, .. } => {
            ffi_with_sdl_native_window_host(*window, body)
        }
    };
}

fn ffi_with_sdl_gl_host_mut<R>(
    entry: &FfiSdlGlHostEntry,
    body: impl FnOnce(&mut flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    return match &entry.origin {
        FfiGlContextOrigin::Caller(_) => None,
        FfiGlContextOrigin::Sdl { window, .. } => {
            ffi_with_sdl_native_window_host_mut(*window, body)
        }
    };
}

// The object a token names, as a pointer into its stable box, when the token is of `tag`, lent on
// this thread through a live host whose context is current, and holds a `T`.
fn ffi_resolve_sdl_gl_object<T: 'static>(token: usize, tag: usize) -> Option<*mut T> {
    if let Some(pointer) = ffi_caller_gl_object(token, tag) {
        let object = unsafe { pointer.as_ref() }?;
        let host = unsafe { object.host.as_ref() }?;
        if host.callback_active.get() {
            return None;
        }
        let mut entry = object.entry.try_borrow_mut().ok()?;
        return entry
            .as_mut()?
            .value
            .downcast_mut::<T>()
            .map(|value| value as *mut T);
    }
    if ffi_is_registry_token(token, FFI_CALLER_GL_OBJECT_TOKEN_TAG)
        || !ffi_is_registry_token(token, tag)
    {
        return None;
    }
    return ffi_with_sdl_gl_registry(|registry| {
        let host = registry.objects.get(&token).filter(|entry| return entry.tag == tag)?.host;
        if !ffi_is_sdl_gl_host_ready(registry, host) {
            return None;
        }
        let entry = registry.objects.get_mut(&token)?;
        return entry.value.downcast_mut::<T>().map(|value| return value as *mut T);
    })
    .flatten();
}

// The host an object token was lent through, when the object is live on this thread.
fn ffi_get_sdl_gl_object_host(token: usize) -> Option<usize> {
    if let Some(pointer) = ffi_caller_gl_object_pointer(token) {
        let object = unsafe { pointer.as_ref() }?;
        let host = unsafe { object.host.as_ref() }?;
        if host.callback_active.get() || host.entry.try_borrow().ok()?.is_none() {
            return None;
        }
        return object
            .entry
            .try_borrow()
            .ok()?
            .as_ref()
            .map(|entry| entry.host);
    }
    return ffi_with_sdl_gl_registry(|registry| return registry.objects.get(&token).map(|entry| return entry.host)).flatten();
}

// Lends `value` through `host` as a new token of `tag`. Fails closed, dropping the value on this
// thread, when the host is not live here or no token can be minted.
fn ffi_lend_sdl_gl_object<T: 'static>(host: usize, tag: usize, value: T) -> usize {
    if let Some(host_pointer) = ffi_caller_gl_owner(host) {
        let Some(host_owner) = (unsafe { host_pointer.as_ref() }) else {
            return 0;
        };
        if host_owner.callback_active.get()
            || host_owner
                .scoped_pass
                .try_borrow()
                .map_or(true, |scope| scope.is_some())
        {
            return 0;
        }
        let Ok(mut host_entry) = host_owner.entry.try_borrow_mut() else {
            return 0;
        };
        let Some(host_entry) = host_entry.as_mut() else {
            return 0;
        };
        let pointer = Box::into_raw(Box::new(FfiCallerGlObjectOwner {
            magic: FFI_CALLER_GL_OBJECT_MAGIC,
            created_thread: std::thread::current().id(),
            host: host_pointer,
            entry: std::cell::RefCell::new(Some(FfiSdlGlObjectEntry {
                tag,
                host,
                value: Box::new(value),
                open_pass: 0,
                pass_state: 0,
                pass_owner: 0,
                pass_kind: FfiSdlGlPassKind::Render,
            })),
        }));
        let Some(token) = ffi_tag_direct_handle(pointer, FFI_CALLER_GL_OBJECT_TOKEN_TAG) else {
            unsafe { drop(Box::from_raw(pointer)) };
            return 0;
        };
        host_entry.objects.push(token);
        return token;
    }
    let Some(token) = ffi_mint_registry_token(tag) else {
        return 0;
    };
    let value: Box<dyn std::any::Any> = Box::new(value);
    let rejected = ffi_with_sdl_gl_registry(move |registry| {
        let Some(entry) = registry.hosts.get_mut(&host) else {
            return Some(value);
        };
        entry.objects.push(token);
        registry.objects.insert(token, FfiSdlGlObjectEntry { tag, host, value, open_pass: 0, pass_state: 0, pass_owner: 0, pass_kind: FfiSdlGlPassKind::Render });
        return None;
    });
    return match rejected {
        Some(None) => token,
        Some(Some(value)) => {
            drop(value);
            0
        }
        None => 0,
    };
}

// Removes an object token from the registry and returns its value, ending a pass it is the open
// pass of. The value is dropped by the caller, outside the registry borrow.
fn ffi_take_sdl_gl_object(token: usize, tag: usize) -> Option<FfiSdlGlObjectEntry> {
    if let Some(pointer) = ffi_caller_gl_object(token, tag) {
        let object = unsafe { pointer.as_ref() }?;
        let host = unsafe { object.host.as_ref() }?;
        host.entry
            .try_borrow_mut()
            .ok()?
            .as_mut()?
            .objects
            .retain(|object| *object != token);
        let entry = object.entry.try_borrow_mut().ok()?.take()?;
        unsafe { drop(Box::from_raw(pointer)) };
        return Some(entry);
    }
    if ffi_is_registry_token(token, FFI_CALLER_GL_OBJECT_TOKEN_TAG)
        || !ffi_is_registry_token(token, tag)
    {
        return None;
    }
    return ffi_with_sdl_gl_registry(|registry| {
        if registry.objects.get(&token).is_none_or(|entry| return entry.tag != tag) {
            return None;
        }
        let entry = registry.objects.remove(&token)?;
        if let Some(host) = registry.hosts.get_mut(&entry.host) {
            host.objects.retain(|object| return *object != token);
        }
        if entry.pass_state != 0 && let Some(state) = registry.objects.get_mut(&entry.pass_state) && state.open_pass == token {
            state.open_pass = 0;
        }
        return Some(entry);
    })
    .flatten();
}

// Ends the open pass of `state` through `end_gl_render_pass`, which restores the pass stack,
// current pass, saved GL state and multisample resolution, then clears the state's open pass.
// Returns false, changing nothing, when the state has no open pass, either object is refused, or
// the end fails or panics.
fn ffi_end_sdl_gl_open_pass(state: usize) -> bool {
    let pass = ffi_with_sdl_gl_object_entry(state, |entry| entry.open_pass).unwrap_or(0);
    if pass == 0 || !ffi_is_sdl_gl_pass_open_on(state, pass) {
        return false;
    }
    let (Some(state_value), Some(pass_value)) = (
        ffi_resolve_sdl_gl_object::<flight_sdk::GlRenderState>(state, FFI_SDL_GL_RENDER_STATE_TOKEN_TAG),
        ffi_resolve_sdl_gl_object::<flight_sdk::GlRenderPass>(pass, FFI_SDL_GL_RENDER_PASS_TOKEN_TAG),
    ) else {
        return false;
    };
    let pass_kind = ffi_with_sdl_gl_object_entry(pass, |entry| entry.pass_kind)
        .unwrap_or(FfiSdlGlPassKind::Render);
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match pass_kind {
        FfiSdlGlPassKind::CubeFace => flight_sdk::end_gl_cube_render_face(unsafe { &*state_value }, unsafe { &*pass_value }),
        FfiSdlGlPassKind::Render | FfiSdlGlPassKind::Effect => flight_sdk::end_gl_render_pass(unsafe { &*state_value }, unsafe { &*pass_value }),
    }));
    if !matches!(ended, Ok(Ok(()))) {
        return false;
    }
    let _ = ffi_with_sdl_gl_object_entry(state, |entry| {
        entry.open_pass = 0;
    });
    return true;
}

// Frees an object token on its host's thread with the host's context current; a token of another
// family, thread or host, or an already freed one, is left alone. Freeing an open pass, or a state
// with a pass open, ends that pass first, exactly once; a pass that cannot be ended is not freed,
// and neither is its state, so nothing drops while GL still holds the pass's saved state.
// Moves the value a token names out of the host registry, ending the token, when the token is of
// `tag`, lent on this thread through a live host whose context is current, and holds a `T`.
fn ffi_take_sdl_gl_value<T: 'static>(token: usize, tag: usize) -> Option<T> {
    ffi_resolve_sdl_gl_object::<T>(token, tag)?;
    let entry = ffi_take_sdl_gl_object(token, tag)?;
    return entry.value.downcast::<T>().ok().map(|value| return *value);
}

fn ffi_release_sdl_gl_object(token: usize, tag: usize) {
    let Some(host) = ffi_get_sdl_gl_object_host(token) else {
        return;
    };
    if !ffi_is_gl_host_ready(host) {
        return;
    }
    let open_state = match tag {
        FFI_SDL_GL_RENDER_PASS_TOKEN_TAG => {
            ffi_with_sdl_gl_object_entry(token, |entry| entry.pass_state).unwrap_or(0)
        }
        FFI_SDL_GL_RENDER_STATE_TOKEN_TAG => token,
        _ => 0,
    };
    let open_pass = ffi_with_sdl_gl_object_entry(open_state, |entry| entry.open_pass)
        .unwrap_or(0);
    let ends_a_pass = open_pass != 0 && (tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG || open_pass == token);
    if ends_a_pass && !ffi_end_sdl_gl_open_pass(open_state) {
        return;
    }
    if ends_a_pass && tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG {
        // The ended pass outlives its state as a closed handle: no consumer accepts it with
        // another state, and freeing it later only releases it.
        let _ = ffi_with_sdl_gl_object_entry(open_pass, |entry| {
            entry.pass_state = 0;
        });
    }
    if let Some(entry) = ffi_take_sdl_gl_object(token, tag) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(entry)));
    }
}

// Whether `pass` is the open pass of `state`, both live on this thread.
fn ffi_is_sdl_gl_pass_open_on(state: usize, pass: usize) -> bool {
    let state_open = ffi_with_sdl_gl_object_entry(state, |entry| {
        entry.tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG && entry.open_pass == pass && pass != 0
    }) == Some(true);
    return state_open
        && ffi_with_sdl_gl_object_entry(pass, |entry| entry.pass_state == state) == Some(true);
}

// Whether `state` has a pass open.
fn ffi_has_sdl_gl_open_pass(state: usize) -> bool {
    return ffi_with_sdl_gl_object_entry(state, |entry| entry.open_pass != 0) == Some(true);
}

// Takes the host entry and every object lent through it out of the registry in one borrow, so a
// second destroy finds nothing.
fn ffi_take_sdl_gl_host(token: usize) -> Option<(FfiSdlGlHostEntry, Vec<(usize, FfiSdlGlObjectEntry)>)> {
    if !ffi_is_registry_token(token, FFI_SDL_GL_HOST_TOKEN_TAG)
        && !ffi_is_registry_token(token, FFI_CALLER_GL_CONTEXT_TOKEN_TAG)
        && !ffi_is_registry_token(token, FFI_SDL_GL_LEGACY_TOKEN_TAG)
    {
        return None;
    }
    if let Some(pointer) = ffi_caller_gl_owner(token) {
        let owner = unsafe { pointer.as_ref() }?;
        if owner.callback_active.get()
            || owner
                .scoped_pass
                .try_borrow()
                .map_or(true, |scope| scope.is_some())
        {
            return None;
        }
        let object_tokens = owner.entry.try_borrow().ok()?.as_ref()?.objects.clone();
        let mut object_pointers = Vec::with_capacity(object_tokens.len());
        for object_token in object_tokens.iter().rev().copied() {
            let object_pointer = ffi_caller_gl_object_pointer(object_token)?;
            let object = unsafe { object_pointer.as_ref() }?;
            if object.host != pointer
                || object
                    .entry
                    .try_borrow()
                    .ok()?
                    .as_ref()
                    .is_none_or(|entry| entry.host != token)
            {
                return None;
            }
            object_pointers.push((object_token, object_pointer));
        }
        let entry = owner.entry.try_borrow_mut().ok()?.take()?;
        let mut objects = Vec::with_capacity(entry.objects.len());
        for (token, pointer) in object_pointers {
            let object = unsafe { pointer.as_ref() }
                .expect("validated caller GL object pointers remain live during teardown");
            let value = object.entry.try_borrow_mut().ok()?.take()?;
            unsafe { drop(Box::from_raw(pointer)) };
            objects.push((token, value));
        }
        return Some((entry, objects));
    }
    if FFI_SDL_GL_SCOPED_PASS
        .try_with(|scope| return scope.borrow().is_some_and(|scope| scope.host == token))
        .unwrap_or(true)
    {
        return None;
    }
    return ffi_with_sdl_gl_registry(|registry| {
        let entry = registry.hosts.remove(&token)?;
        let objects = entry.objects.iter().rev().filter_map(|object| return registry.objects.remove(object).map(|value| return (*object, value))).collect();
        return Some((entry, objects));
    })
    .flatten();
}

// Tears a taken host down in the Rust order: every open pass ends exactly once through
// `end_gl_render_pass` with the context current, GL objects drop newest first, render states are
// destroyed, then the vertex array, the context state, the acquired context, the capability's hold
// on the surface and the SDL host itself. Runs once; a panic anywhere is contained and the rest of
// the teardown still runs.
fn ffi_destroy_sdl_gl_host_entry(entry: FfiSdlGlHostEntry, objects: Vec<(usize, FfiSdlGlObjectEntry)>) -> bool {
    let FfiSdlGlHostEntry { context_state, origin, objects: _ } = entry;
    drop(context_state);
    let owned = ffi_gl_context_owned_objects(objects);
    return match origin {
        // Currentness cannot be queried portably for a foreign context. Destruction has the same
        // explicit-current precondition as every other caller-owned GL operation.
        FfiGlContextOrigin::Caller(owner) => flight_sdk::destroy_gl_context_owner(owner, owned, true),
        #[cfg(feature = "host-sdl")]
        FfiGlContextOrigin::Sdl { context, window } => {
            // Without its window the host cannot make the context current: everything is dropped
            // without a GL call.
            ffi_with_sdl_native_window_host(window, move |host| {
                return flight_host_sdl::destroy_sdl_host_gl_context(host, context, owned);
            }) == Some(true)
        }
    };
}

// The objects a host lent, given newest first, in creation order for the Rust teardown: render
// states keep their state, the pass a state holds open is linked to that state, and everything else
// is only released.
fn ffi_gl_context_owned_objects(mut objects: Vec<(usize, FfiSdlGlObjectEntry)>) -> Vec<flight_sdk::GlContextOwnedObject> {
    objects.reverse();
    let open_passes: Vec<(usize, usize)> = objects
        .iter()
        .enumerate()
        .filter(|(_, (_, object))| return object.tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG && object.open_pass != 0)
        .map(|(index, (_, object))| return (object.open_pass, index))
        .collect();
    return objects
        .into_iter()
        .map(|(token, object)| {
            let kind = match object.pass_kind {
                FfiSdlGlPassKind::CubeFace => flight_sdk::GlContextOwnedPassKind::CubeFace,
                FfiSdlGlPassKind::Render | FfiSdlGlPassKind::Effect => flight_sdk::GlContextOwnedPassKind::Render,
            };
            let state = open_passes.iter().find(|(pass, _)| return *pass == token).map(|(_, state)| return *state);
            let FfiSdlGlObjectEntry { tag, value, .. } = object;
            if tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG {
                return match value.downcast::<flight_sdk::GlRenderState>() {
                    Ok(state) => flight_sdk::GlContextOwnedObject::RenderState(state),
                    Err(value) => flight_sdk::GlContextOwnedObject::Value(value),
                };
            }
            if tag == FFI_SDL_GL_RENDER_PASS_TOKEN_TAG && let Some(state) = state {
                return match value.downcast::<flight_sdk::GlRenderPass>() {
                    Ok(pass) => flight_sdk::GlContextOwnedObject::OpenPass { pass: *pass, state, kind },
                    Err(value) => flight_sdk::GlContextOwnedObject::Value(value),
                };
            }
            return flight_sdk::GlContextOwnedObject::Value(value);
        })
        .collect();
}

#[cfg(test)]
fn count_sdl_gl_objects() -> usize {
    return ffi_with_sdl_gl_registry(|registry| return registry.objects.len()).unwrap_or(0);
}

// Registers an object of `tag` lent through `host` on this thread without a live host behind it,
// as a destroyed or not-current host leaves its tokens, and returns its token.
#[cfg(test)]
fn insert_sdl_gl_test_object(host: usize, tag: usize, open_pass: usize, pass_state: usize) -> usize {
    let token = ffi_mint_registry_token(tag).unwrap();
    let _ = ffi_with_sdl_gl_registry(|registry| {
        registry.objects.insert(token, FfiSdlGlObjectEntry { tag, host, value: Box::new(()), open_pass, pass_state, pass_owner: 0, pass_kind: FfiSdlGlPassKind::Render });
    });
    return token;
}

fn ffi_sdl_gl_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', " ")).map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

// The live host a handle names on this thread. SDL hosts are registry tokens; direct caller
// owners follow ordinary invalid C handle rules after destruction.
fn ffi_resolve_sdl_gl_host(host: *const FfiGlContextHandle) -> Option<usize> {
    let token = host.addr();
    if ffi_is_registry_token(token, FFI_CALLER_GL_CONTEXT_TOKEN_TAG) {
        return ffi_is_caller_gl_context(token).then_some(token);
    }
    if !ffi_is_registry_token(token, FFI_SDL_GL_HOST_TOKEN_TAG) {
        if !ffi_is_registry_token(token, FFI_SDL_GL_LEGACY_TOKEN_TAG) {
            return None;
        }
    }
    return ffi_with_sdl_gl_registry(|registry| return registry.hosts.contains_key(&token)).filter(|live| return *live).map(|_| return token);
}

// Runs `body` with a live host whose context is current on this thread.
fn ffi_with_ready_sdl_gl_host<R>(host: *const FfiGlContextHandle, body: impl FnOnce(&FfiSdlGlHostEntry) -> R) -> Option<R> {
    let token = ffi_resolve_sdl_gl_host(host)?;
    if let Some(owner) = ffi_caller_gl_owner(token).and_then(|pointer| unsafe { pointer.as_ref() }) {
        if owner.callback_active.get()
            || owner
                .scoped_pass
                .try_borrow()
                .map_or(true, |scope| scope.is_some())
        {
            return None;
        }
        let entry = owner.entry.try_borrow().ok()?;
        return entry.as_ref().map(body);
    }
    return ffi_with_sdl_gl_registry(|registry| {
        if !ffi_is_sdl_gl_host_ready(registry, token) {
            return None;
        }
        let entry = registry.hosts.get(&token)?;
        return Some(body(entry));
    })
    .flatten();
}

fn ffi_resolve_sdl_gl_render_state(state: *const flight_sdk::GlRenderState) -> Option<*mut flight_sdk::GlRenderState> {
    let host = ffi_get_sdl_gl_object_host(state.addr())?;
    let scoped = if let Some(owner) = ffi_caller_gl_owner(host).and_then(|pointer| unsafe { pointer.as_ref() }) {
        owner.scoped_pass.try_borrow().map_or(true, |scope| scope.is_some())
    } else {
        FFI_SDL_GL_SCOPED_PASS
        .try_with(|scope| return scope.borrow().is_some())
        .unwrap_or(true)
    };
    if scoped {
        return None;
    }
    return ffi_resolve_sdl_gl_object(state.addr(), FFI_SDL_GL_RENDER_STATE_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_render_call(
    state: *const flight_sdk::GlRenderState,
    pass: *const flight_sdk::GlRenderPass,
) -> Option<(*mut flight_sdk::GlRenderState, *mut flight_sdk::GlRenderPass)> {
    let state_token = state.addr();
    let host = ffi_get_sdl_gl_object_host(state_token)?;
    let scoped = if let Some(owner) = ffi_caller_gl_owner(host).and_then(|pointer| unsafe { pointer.as_ref() }) {
        *owner.scoped_pass.try_borrow().ok()?
    } else {
        FFI_SDL_GL_SCOPED_PASS
            .try_with(|scope| return *scope.borrow())
            .ok()
            .flatten()
    };
    if let Some(scoped) = scoped {
        let exact = state_token == scoped.state_token
                && pass.addr() == scoped.pass_token
                && ffi_is_gl_host_ready(scoped.host)
                && ffi_with_sdl_gl_object_entry(scoped.state_token, |entry| {
                    entry.tag == FFI_SDL_GL_RENDER_STATE_TOKEN_TAG
                        && entry.host == scoped.host
                        && entry.open_pass == scoped.pass_token
                }) == Some(true);
        return exact.then_some((scoped.state, scoped.pass));
    }
    let state_value = ffi_resolve_sdl_gl_render_state(state)?;
    let pass_value = ffi_resolve_sdl_gl_render_pass(pass)?;
    return ffi_is_sdl_gl_pass_open_on(state.addr(), pass.addr())
        .then_some((state_value, pass_value));
}
fn ffi_resolve_sdl_gl_texture_render_target(target: *const flight_sdk::GlTextureRenderTarget) -> Option<*mut flight_sdk::GlTextureRenderTarget> {
    return ffi_resolve_sdl_gl_object(target.addr(), FFI_SDL_GL_TEXTURE_RENDER_TARGET_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_screen_render_target(target: *const flight_sdk::GlScreenRenderTarget) -> Option<*mut flight_sdk::GlScreenRenderTarget> {
    return ffi_resolve_sdl_gl_object(target.addr(), FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_cube_render_target(target: *const flight_sdk::GlCubeRenderTarget) -> Option<*mut flight_sdk::GlCubeRenderTarget> {
    return ffi_resolve_sdl_gl_object(target.addr(), FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_render_pass(pass: *const flight_sdk::GlRenderPass) -> Option<*mut flight_sdk::GlRenderPass> {
    return ffi_resolve_sdl_gl_object(pass.addr(), FFI_SDL_GL_RENDER_PASS_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_scene_2d_render_proxies(proxies: *const std::ffi::c_void) -> Option<*mut flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>> {
    return ffi_resolve_sdl_gl_object(proxies.addr(), FFI_SDL_GL_SCENE_2D_RENDER_PROXIES_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_render_view_resources(resources: *const flight_sdk::GlRenderViewResources) -> Option<*mut flight_sdk::GlRenderViewResources> {
    return ffi_resolve_sdl_gl_object(resources.addr(), FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_effect_state(state: *const flight_sdk::GlEffectState) -> Option<*mut flight_sdk::GlEffectState> {
    return ffi_resolve_sdl_gl_object(state.addr(), FFI_SDL_GL_EFFECT_STATE_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_render_texture_pool(pool: *const flight_sdk::GlRenderTexturePool) -> Option<*mut flight_sdk::GlRenderTexturePool> {
    return ffi_resolve_sdl_gl_object(pool.addr(), FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG);
}
/// A token for one GL custom draw opened explicitly on an SDL GL render state. It is a registry
/// token, never a pointer to memory.
pub struct FfiGlCustomDraw {
    _token_only: [u8; 0],
}

// One explicit GL custom draw: the commands recorded for the pass it was opened on, and the render
// state token they replay into when it ends.
struct FfiGlCustomDrawEntry {
    ended: bool,
    recorder: flight_sdk::GlCustomDrawRecorder,
    state: usize,
}

// Runs `command` on the recorder of an open custom draw token. NULL, forged, stale, other-thread
// and ended tokens, and a contained panic, return None.
fn ffi_with_gl_custom_draw_recorder<R>(draw: *mut FfiGlCustomDraw, command: impl FnOnce(&mut flight_sdk::GlCustomDrawRecorder) -> R) -> Option<R> {
    let entry = ffi_resolve_sdl_gl_object::<FfiGlCustomDrawEntry>(draw.addr(), FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG)?;
    let entry = unsafe { &mut *entry };
    if entry.ended {
        return None;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| command(&mut entry.recorder))).ok();
}
fn ffi_resolve_sdl_gl_shape_renderer_data(data: *const flight_sdk::GlShapeRendererData) -> Option<*mut flight_sdk::GlShapeRendererData> {
    return ffi_resolve_sdl_gl_object(data.addr(), FFI_SDL_GL_SHAPE_RENDERER_DATA_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_buffer(value: *const flight_sdk::GlCustomBuffer) -> Option<*mut flight_sdk::GlCustomBuffer> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_BUFFER_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_shader_program(value: *const flight_sdk::GlCustomShaderProgram) -> Option<*mut flight_sdk::GlCustomShaderProgram> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_SHADER_PROGRAM_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_sampler(value: *const flight_sdk::GlCustomSampler) -> Option<*mut flight_sdk::GlCustomSampler> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_SAMPLER_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_texture(value: *const flight_sdk::GlCustomTexture) -> Option<*mut flight_sdk::GlCustomTexture> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_TEXTURE_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_texture_view(value: *const flight_sdk::GlCustomTextureView) -> Option<*mut flight_sdk::GlCustomTextureView> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_TEXTURE_VIEW_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_render_pipeline(value: *const flight_sdk::GlCustomRenderPipeline) -> Option<*mut flight_sdk::GlCustomRenderPipeline> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_custom_render_pipeline_descriptor(value: *const flight_sdk::GlCustomRenderPipelineDescriptor) -> Option<*mut flight_sdk::GlCustomRenderPipelineDescriptor> {
    return ffi_resolve_sdl_gl_object(value.addr(), FFI_SDL_GL_CUSTOM_RENDER_PIPELINE_DESCRIPTOR_TOKEN_TAG);
}
fn ffi_resolve_sdl_gl_native_texture(handle: *const FfiGlTextureHandle) -> Option<glow::NativeTexture> {
    let token = handle.addr();
    let host = ffi_get_sdl_gl_object_host(token)?;
    let native = ffi_resolve_sdl_gl_object::<FfiSdlGlNativeTexture>(
        token,
        FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG,
    )?;
    return (ffi_get_sdl_gl_object_host(unsafe { &*native }.owner) == Some(host))
        .then_some(unsafe { &*native }.texture);
}

// A screen or texture render target token, as the GL render target it names.
fn ffi_resolve_sdl_gl_any_render_target(target: *const std::ffi::c_void) -> Option<*mut dyn flight_sdk::GlRenderTarget> {
    if let Some(texture) = ffi_resolve_sdl_gl_object::<flight_sdk::GlTextureRenderTarget>(target.addr(), FFI_SDL_GL_TEXTURE_RENDER_TARGET_TOKEN_TAG) {
        return Some(texture as *mut dyn flight_sdk::GlRenderTarget);
    }
    return ffi_resolve_sdl_gl_object::<flight_sdk::GlScreenRenderTarget>(target.addr(), FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG)
        .map(|screen| return screen as *mut dyn flight_sdk::GlRenderTarget);
}

// The borrowed built-in handle a registered GL quad material renderer is, or NULL when it is not a
// built-in.
fn ffi_borrow_builtin_gl_quad_material_renderer(renderer: Option<&'static dyn flight_sdk::GlQuadMaterialRenderer>) -> *const FfiBuiltinGlQuadMaterialRenderer {
    let Some(renderer) = renderer else {
        return std::ptr::null();
    };
    let builtin: &'static flight_sdk::StandardGlQuadMaterialRenderer = &flight_sdk::scene2d_gl::contract::STANDARD_GL_QUAD_MATERIAL_RENDERER;
    let address = std::ptr::from_ref(renderer).cast::<()>().addr();
    if address == std::ptr::from_ref(builtin).addr() {
        return std::ptr::from_ref(builtin).cast();
    }
    return std::ptr::null();
}
"##;

pub const SDL_GL_WRAPPERS: &[HostWrapper] = &[
    HostWrapper {
        name: "flight_create_caller_gl_context",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates Flight's directly owned GL context state over the native GL context the caller has already made current on this thread. No process-global or thread-local owner registry is used. get_proc_address is invoked synchronously during this call only with a borrowed NUL-terminated entry-point name and caller-owned user_data; it must return ABI-correct pointers that remain valid for the native context lifetime. The returned owner is confined to this thread. Keep the same native context current for every operation through it and for flight_destroy_caller_gl_context. Flight creates and owns its context state and one vertex array, but never owns, presents or destroys the caller's native context. Returns NULL for a NULL loader, a refused GL context, or a contained Rust panic; flight_explain_caller_gl_context_failure returns the last failure on this thread. The callback must return normally and no foreign exception may cross the call."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_caller_gl_context|FfiGlContextHandle"]
#[doc = "flight-ffi nullable|user_data"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_caller_gl_context(get_proc_address: Option<extern "C" fn(*const std::ffi::c_char, *mut std::ffi::c_void) -> *const std::ffi::c_void>, user_data: *mut std::ffi::c_void) -> *mut FfiGlContextHandle {
    let Some(get_proc_address) = get_proc_address else {
        ffi_record_sdl_gl_failure("the caller GL entry-point loader is NULL".to_string());
        return std::ptr::null_mut();
    };
    let user_data = user_data.addr();
    let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<FfiSdlGlHostEntry, String> {
        let owner = unsafe {
            flight_sdk::create_gl_context_owner_from_loader(|name| {
                return get_proc_address(name.as_ptr(), std::ptr::with_exposed_provenance_mut(user_data));
            })
        }?;
        return Ok(FfiSdlGlHostEntry {
            context_state: std::rc::Rc::clone(flight_sdk::get_gl_context_owner_state(&owner)),
            origin: FfiGlContextOrigin::Caller(owner),
            objects: Vec::new(),
        });
    }));
    let entry = match created {
        Ok(Ok(entry)) => entry,
        Ok(Err(message)) => {
            ffi_record_sdl_gl_failure(message);
            return std::ptr::null_mut();
        }
        Err(_) => {
            ffi_record_sdl_gl_failure("the caller GL context panicked during creation".to_string());
            return std::ptr::null_mut();
        }
    };
    let owner = Box::new(FfiCallerGlContextOwner {
        magic: FFI_CALLER_GL_MAGIC,
        created_thread: std::thread::current().id(),
        entry: std::cell::RefCell::new(Some(entry)),
        callback_active: std::cell::Cell::new(false),
        scoped_pass: std::cell::RefCell::new(None),
    });
    let pointer = Box::into_raw(owner);
    let Some(token) = ffi_tag_direct_handle(pointer, FFI_CALLER_GL_CONTEXT_TOKEN_TAG) else {
        let owner = unsafe { Box::from_raw(pointer) };
        if let Some(entry) = owner.entry.into_inner() {
            let _ = ffi_destroy_sdl_gl_host_entry(entry, Vec::new());
        }
        ffi_record_sdl_gl_failure("the caller GL context alignment could not be tagged".to_string());
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(token);
}"#,
    },
    HostWrapper {
        name: "flight_destroy_caller_gl_context",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Destroys a caller GL context owner and every Flight GL object lent through it, exactly once. The caller must make the same native context current on this thread first. Open passes end, render states are destroyed, objects are released newest first and Flight's vertex array is deleted; the caller's native context is neither presented nor destroyed. NULL, SDL-owned and other-thread handles are ignored. After return, the direct context owner is an invalid C handle and must not be used again. No foreign exception may cross the call."]
#[doc = "flight-ffi nullable|context"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_caller_gl_context(context: *mut FfiGlContextHandle) {
    let Some(pointer) = ffi_caller_gl_owner(context.addr()) else {
        return;
    };
    let Some((entry, objects)) = ffi_take_sdl_gl_host(context.addr()) else {
        return;
    };
    let _ = ffi_destroy_sdl_gl_host_entry(entry, objects);
    unsafe { drop(Box::from_raw(pointer)) };
}"#,
    },
    HostWrapper {
        name: "flight_explain_caller_gl_context_failure",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned description of the last caller GL context creation failure on this thread, or NULL when none was recorded. The result is independent of the native context and must be released with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_caller_gl_context_failure() -> *mut std::ffi::c_char {
    let message = FFI_SDL_WINDOW_FAILURE.try_with(|failure| failure.borrow().clone()).ok().flatten();
    return message.map_or(std::ptr::null_mut(), |message| return ffi_sdl_gl_owned_c_string(&message));
}"#,
    },
    HostWrapper {
        name: "flight_create_sdl_host_options",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns owned SDL host options selecting the GL backend: a window of title, width and height logical pixels, shown when visible. A NULL or non-UTF-8 title takes an empty title. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sdl_host_options|flight_host_sdl::SdlHostOptions"]
#[doc = "flight-ffi nullable|title"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_options(title: *const std::ffi::c_char, width: f64, height: f64, visible: bool) -> *mut flight_host_sdl::SdlHostOptions {
    let title = if title.is_null() { None } else { unsafe { std::ffi::CStr::from_ptr(title) }.to_str().ok() };
    return Box::into_raw(Box::new(flight_host_sdl::create_sdl_gl_window_options(title, width, height, visible)));
}"#,
    },
    HostWrapper {
        name: "flight_free_sdl_host_options",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Frees options from flight_create_sdl_host_options. NULL is ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_sdl_host_options(options: *mut flight_host_sdl::SdlHostOptions) {
    if !options.is_null() {
        drop(unsafe { Box::from_raw(options) });
    }
}"#,
    },
    HostWrapper {
        name: "flight_set_sdl_host_options_stencil",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Requests or disables an 8-bit stencil buffer on owned SDL GL host options before flight_create_sdl_host consumes them. This is the C configuration path required by GL vector clipping. Returns false for NULL options or options selecting WGPU, which always uses its own depth-stencil attachment."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_options_stencil(options: *mut flight_host_sdl::SdlHostOptions, stencil: bool) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else {
        return false;
    };
    if options.render_backend != flight_host_sdl::SdlHostRenderBackend::Gl {
        return false;
    }
    let context = options.gl_context_options.get_or_insert_with(Default::default);
    let attributes = context.context_attributes.get_or_insert_with(Default::default);
    attributes.stencil = Some(stencil);
    return true;
}"#,
    },
    HostWrapper {
        name: "flight_create_sdl_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates the process's SDL host on the calling thread with the selected GL, WGPU or no-renderer backend. GL creation makes its context current and initializes Flight drawing. Returns an opaque host handle, or NULL when SDL, its window or the backend fails or another SDL host is live; flight_explain_sdl_host_failure says why. NULL options take an 800x600 visible window. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_sdl_host|FfiSdlGlHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host(options: *const flight_host_sdl::SdlHostOptions) -> *mut FfiSdlGlHostHandle {
    return unsafe { ffi_create_sdl_host_with(None, options) };
}"#,
    },
    HostWrapper {
        name: "flight_create_sdl_host_on_native_event_loop",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates an SDL host exactly as flight_create_sdl_host does, as one window of a caller-owned SDL native event loop from flight_create_sdl_native_event_loop. Every window of that loop shares one SDL context and event queue, and each host receives only its own window events. The host pumps and exits only its own window, so one window can close and be destroyed while the others keep running; the caller destroys every window, then the loop. Returns NULL for a NULL, busy, wrong-thread or non-SDL loop, or when SDL, its window or the backend fails; flight_explain_sdl_host_failure says why. NULL options take an 800x600 visible window. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_sdl_host|FfiSdlGlHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_on_native_event_loop(event_loop: *mut FfiNativeEventLoopHandle, options: *const flight_host_sdl::SdlHostOptions) -> *mut FfiSdlGlHostHandle {
    if !ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Sdl) {
        ffi_record_sdl_gl_failure("the SDL native event loop is invalid, busy or wrong-thread".to_string());
        return std::ptr::null_mut();
    }
    return unsafe { ffi_create_sdl_host_with(Some(event_loop), options) };
}"#,
    },
    HostWrapper {
        name: "flight_destroy_sdl_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Destroys the host and every GL object lent through it, exactly once: open passes end, render states are destroyed and GL objects are released newest first with the context current, then the vertex array, the GL context and the window close. Teardown is refused while a pump or run callback is active, or while a WGPU frame is open. Return from the callback or end the frame and retry. Every handle the host lent is stale after successful teardown. NULL and a forged, stale or already destroyed host are ignored; a failure SDL reports while closing is recorded for flight_explain_sdl_host_failure. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|host"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_sdl_host(host: *mut FfiSdlGlHostHandle) {
    if ffi_is_sdl_host_run_active(host.addr()) {
        ffi_record_sdl_gl_failure("return from the SDL run callback before destroying the host".to_string());
        return;
    }
    if ffi_sdl_wgpu_compat_pointer(host.addr()).is_some() {
        ffi_destroy_sdl_wgpu_window(host.addr());
        return;
    }
    if ffi_sdl_gl_compat_pointer(host.addr()).is_some() {
        if ffi_is_sdl_gl_compat_dispatch_active(host.addr()) {
            ffi_record_sdl_gl_failure("return from the SDL GL pump before destroying the host".to_string());
            return;
        }
        let Some((entry, objects)) = ffi_take_sdl_gl_host(host.addr()) else {
            ffi_record_sdl_gl_failure("return from the SDL GL callback before destroying the host".to_string());
            return;
        };
        let _ = ffi_destroy_sdl_gl_host_entry(entry, objects);
        ffi_destroy_sdl_gl_window(host.addr());
        return;
    }
}"#,
    },
    HostWrapper {
        name: "flight_explain_sdl_host_failure",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned description of the last SDL host failure on this thread, or NULL when none occurred. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_sdl_host_failure() -> *mut std::ffi::c_char {
    let message = FFI_SDL_WINDOW_FAILURE.try_with(|failure| failure.borrow().clone()).ok().flatten();
    return message.map_or(std::ptr::null_mut(), |message| return ffi_sdl_gl_owned_c_string(&message));
}"#,
    },
    HostWrapper {
        name: "flight_pump_sdl_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Drains pending SDL events once. Returns 0 to continue, 1 when the window asked to exit (writing the exit code to exit_code when it is not NULL), and -1 for a refused host or an SDL failure (flight_explain_sdl_host_failure says why). SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|exit_code"]
#[doc = "flight-ffi lowering|param|exit_code|out-values|exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_sdl_host(host: *mut FfiGlContextHandle, exit_code: *mut i32) -> i32 {
    return unsafe { flight_pump_sdl_host_timeout(host, 0, exit_code) };
}"#,
    },
    HostWrapper {
        name: "flight_pump_sdl_host_timeout",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Wait up to timeout_ms for the first event, then pump as flight_pump_sdl_host. Zero polls. A native wake interrupts the wait."]
#[doc = "flight-ffi nullable|exit_code"]
#[doc = "flight-ffi lowering|param|exit_code|out-values|exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_sdl_host_timeout(host: *mut FfiGlContextHandle, timeout_ms: u32, exit_code: *mut i32) -> i32 {
    if ffi_is_sdl_host_run_active(host.addr()) {
        ffi_record_sdl_gl_failure("the SDL host is running under flight_run_sdl_host; its run pumps it".to_string());
        return -1;
    }
    let pumped = ffi_pump_sdl_window_once(host, timeout_ms);
    return match pumped {
        Some(Ok(flight_host_sdl::SdlPumpStatus::Continue)) => 0,
        Some(Ok(flight_host_sdl::SdlPumpStatus::Exit(code))) => {
            if let Some(exit_code) = unsafe { exit_code.as_mut() } {
                *exit_code = code;
            }
            1
        }
        Some(Err(failure)) => {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            -1
        }
        None => -1,
    };
}"#,
    },
    HostWrapper {
        name: "flight_attach_sdl_host_pointer_input",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Attaches the host's normalized SDL pointer ingress to manager without exposing the host-owned ingress capability or input-source records to C. manager must be a live handle returned by flight_create_input_manager. Returns false for a refused host, a NULL manager or a contained panic; otherwise the manager receives pointer events drained by flight_pump_sdl_host until flight_detach_sdl_host_pointer_input. manager is borrowed for the call and retains its own attachment. Detach before destroying the SDL host, then free the manager. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_attach_sdl_host_pointer_input(host: *mut FfiGlContextHandle, manager: *const std::ffi::c_void) -> bool {
    if manager.is_null() {
        return false;
    }
    let Some((ingress, source)) = ffi_with_ready_sdl_gl_host(host, |entry| {
        return ffi_with_sdl_gl_host(entry, |host| {
            return (
                flight_host_sdl::get_sdl_host_input_ingress_capability(host).clone(),
                flight_host_sdl::get_sdl_host_input_source(host).clone(),
            );
        });
    }).flatten() else {
        return false;
    };
    let manager = unsafe { &*(manager as *const flight_sdk::Ref<flight_sdk::InputManager>) };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::attach_pointer_input(&ingress, manager, &source, None);
    }))
    .is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_detach_sdl_host_pointer_input",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Detaches the host's pointer ingress from manager using the same host-owned source identity flight_attach_sdl_host_pointer_input attached. manager must be the live handle passed to attach. Call detach before destroying the SDL host, then free the manager. Returns false for a refused host, a NULL manager or a contained panic; otherwise the attachment is absent when the call returns. manager is borrowed for the call. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_detach_sdl_host_pointer_input(host: *mut FfiGlContextHandle, manager: *const std::ffi::c_void) -> bool {
    if manager.is_null() {
        return false;
    }
    let Some(source) = ffi_with_ready_sdl_gl_host(host, |entry| {
        return ffi_with_sdl_gl_host(entry, |host| {
            return flight_host_sdl::get_sdl_host_input_source(host).clone();
        });
    }).flatten() else {
        return false;
    };
    let manager = unsafe { &*(manager as *const flight_sdk::Ref<flight_sdk::InputManager>) };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::detach_pointer_input(manager, &source);
    }))
    .is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_explain_sdl_pump_status",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns an owned description of a pump status from flight_pump_sdl_host: 0 continue, 1 exit with exit_code. Any other status returns NULL. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_sdl_pump_status(status: i32, exit_code: i32) -> *mut std::ffi::c_char {
    let status = match status {
        0 => flight_host_sdl::SdlPumpStatus::Continue,
        1 => flight_host_sdl::SdlPumpStatus::Exit(exit_code),
        _ => return std::ptr::null_mut(),
    };
    return ffi_sdl_gl_owned_c_string(flight_host_sdl::explain_sdl_pump_status(status));
}"#,
    },
    HostWrapper {
        name: "flight_make_sdl_host_gl_context_current",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Makes the host's GL context current on the calling thread. Returns false for a refused host or when SDL fails. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_make_sdl_host_gl_context_current(host: *mut FfiGlContextHandle) -> bool {
    let Some(token) = ffi_resolve_sdl_gl_host(host) else {
        return false;
    };
    let made = ffi_with_sdl_gl_registry(|registry| {
        let entry = registry.hosts.get(&token)?;
        return ffi_with_sdl_gl_host(entry, |host| {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_host_sdl::make_sdl_host_gl_context_current(host))).ok();
        })
        .flatten();
    })
    .flatten();
    return match made {
        Some(Ok(())) => true,
        Some(Err(failure)) => {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            false
        }
        None => false,
    };
}"#,
    },
    HostWrapper {
        name: "flight_force_sdl_host_gl_context_loss",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Forces loss of the SDL GL context for tests on the creator thread. Releases the old context and reports loss once until flight_restore_sdl_host_gl_context succeeds. Returns false for a refused host or a panic."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_force_sdl_host_gl_context_loss(host: *mut FfiGlContextHandle) -> bool {
    let Some(token) = ffi_resolve_sdl_gl_host(host) else {
        return false;
    };
    let result = ffi_with_sdl_gl_registry(|registry| {
        let entry = registry.hosts.get(&token)?;
        return ffi_with_sdl_gl_host_mut(entry, |host| {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_host_sdl::force_sdl_host_gl_context_loss(host))).ok();
        })
        .flatten();
    })
    .flatten();
    return match result {
        Some(Ok(())) => true,
        Some(Err(failure)) => {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            false
        }
        None => false,
    };
}"#,
    },
    HostWrapper {
        name: "flight_restore_sdl_host_gl_context",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Replaces the host's GL context with a new one on the same window, created with the window's original GL options, and makes it current. Use it after the context is lost; on a live context it replaces that one too. Every GL subscriber hears lost before the old context goes and restored only once the new one is current. Everything made through the old context is invalid afterwards: GL objects, render states and any context token acquired before the call; rebuild them on restored. Returns false for a refused host or when SDL cannot make the new context (flight_explain_sdl_host_failure says why); the host then stays lost and the call may be repeated. SDL GL host calls must come from the thread that created the host. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_restore_sdl_host_gl_context(host: *mut FfiGlContextHandle) -> bool {
    let Some(token) = ffi_resolve_sdl_gl_host(host) else {
        return false;
    };
    let restored = ffi_with_sdl_gl_registry(|registry| {
        let entry = registry.hosts.get(&token)?;
        return ffi_with_sdl_gl_host_mut(entry, |host| {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_host_sdl::restore_sdl_host_gl_context(host))).ok();
        })
        .flatten();
    })
    .flatten();
    return match restored {
        Some(Ok(())) => true,
        Some(Err(failure)) => {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            false
        }
        None => false,
    };
}"#,
    },
    HostWrapper {
        name: "flight_explain_sdl_host_gl_reset_detection",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Describes GL reset polling without consuming a reset. Returns NULL for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_sdl_host_gl_reset_detection(host: *mut FfiGlContextHandle) -> *mut std::ffi::c_char {
    return ffi_with_ready_sdl_gl_host(host, |entry| {
        ffi_with_sdl_gl_host(entry, flight_host_sdl::explain_sdl_host_gl_reset_detection)
    }).flatten().map(ffi_sdl_gl_owned_c_string).unwrap_or(std::ptr::null_mut());
}"#,
    },
    HostWrapper {
        name: "flight_is_sdl_host_gl_context_current",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns whether the host's GL context is current on the calling thread. False for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_sdl_host_gl_context_current(host: *mut FfiGlContextHandle) -> bool {
    return ffi_with_ready_sdl_gl_host(host, |entry| return ffi_with_sdl_gl_host(entry, |_| ()).is_some()).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_present_sdl_host_gl",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Swaps the host window's GL buffers, showing what was drawn to its screen target. Returns false for a refused host or when SDL fails. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_present_sdl_host_gl(host: *mut FfiGlContextHandle) -> bool {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
        if let Some(Err(failure)) = ffi_with_sdl_wgpu_compat_host(owner, |host| {
            Some(flight_host_sdl::present_sdl_host_gl(host))
        }) {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
        }
        return false;
    }
    let presented = ffi_with_ready_sdl_gl_host(host, |entry| {
        return ffi_with_sdl_gl_host(entry, |host| {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_host_sdl::present_sdl_host_gl(host))).ok();
        })
        .flatten();
    }).flatten();
    return match presented {
        Some(Ok(())) => true,
        Some(Err(failure)) => {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            false
        }
        None => false,
    };
}"#,
    },
    HostWrapper {
        name: "flight_read_sdl_host_gl_pixels",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Reads the width by height rectangle at x, y of the host window's default framebuffer, bottom-up as GL stores it, into out as tightly packed RGBA8 rows, out_len bytes long. Read after drawing to the host's screen render target and before flight_present_sdl_host_gl. Returns false for a refused host, a NULL out, a negative size, an out_len short of width * height * 4, or when GL reports an error. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_sdl_host_gl_pixels(host: *mut FfiGlContextHandle, x: i32, y: i32, width: i32, height: i32, out: *mut u8, out_len: usize) -> bool {
    if out.is_null() || out_len > isize::MAX as usize {
        return false;
    }
    return ffi_with_ready_sdl_gl_host(host, |entry| {
        if ffi_with_sdl_gl_host(entry, |_| ()).is_none() {
            return false;
        }
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let output = unsafe { std::slice::from_raw_parts_mut(out, out_len) };
            flight_sdk::read_gl_default_framebuffer_pixels(
                &entry.context_state.gl, x, y, width, height, output,
            )
        })).unwrap_or(false);
    }).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_read_sdl_host_canvas_surface_pixels",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Copies a live Canvas surface created by this SDL host into out as tightly packed straight-alpha RGBA8 rows, top row first, writes its device extent to width and height, and returns true. Returns false without writing dimensions for a refused host, NULL pointer, foreign or destroyed surface, or out_len short of width * height * 4. The surface may be either the owned host surface or an alias from flight_create_canvas_surface_from_native_handle; destroying the owned host surface invalidates both. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi lowering|param|width|out-values|width"]
#[doc = "flight-ffi lowering|param|height|out-values|height"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_sdl_host_canvas_surface_pixels(host: *mut FfiGlContextHandle, surface: *const std::ffi::c_void, out: *mut u8, out_len: usize, width: *mut u32, height: *mut u32) -> bool {
    if surface.is_null() || out.is_null() || width.is_null() || height.is_null() {
        return false;
    }
    return ffi_with_ready_sdl_gl_host(host, |entry| {
        return ffi_with_sdl_gl_host(entry, |host| {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let surface = unsafe { &*surface.cast::<flight_sdk::Ref<flight_sdk::CanvasSurface>>() };
                let erased: flight_sdk::SurfaceRef = surface.clone();
                let mut pixels = Vec::new();
                let Some((surface_width, surface_height)) = host.read_canvas_surface_pixels(&mut pixels, &erased) else {
                    return false;
                };
                if out_len < pixels.len() {
                    return false;
                }
                unsafe {
                    std::ptr::copy_nonoverlapping(pixels.as_ptr(), out, pixels.len());
                    width.write(surface_width);
                    height.write(surface_height);
                }
                return true;
            }))
            .unwrap_or(false);
        })
        .unwrap_or(false);
    })
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_register_gl_blend_mode",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Registers realization (copied; build one with flight_create_gl_blend_realization and set its src, dst and equation) as the GL fixed-function blend for the blend mode named by blend_mode (borrowed UTF-8), replacing any earlier one. A node or material that names that blend mode then draws with it. Returns false for a refused state, NULL or invalid UTF-8 blend_mode, or NULL realization. SDL GL host calls must come from the thread that created the host. A Rust panic is contained and returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_gl_blend_mode(state: *mut flight_sdk::GlRenderState, blend_mode: *const std::ffi::c_char, realization: *const flight_sdk::GlBlendRealization) -> bool {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(blend_mode) = (unsafe { ffi_c_str(blend_mode) }) else {
        return false;
    };
    let Some(realization) = (unsafe { realization.as_ref() }).copied() else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::register_gl_blend_mode(unsafe { &mut *state }, blend_mode.to_string(), realization);
        return true;
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_select_gl_compressed_texture_format",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the index of the first canonical TextureContainerFormat candidate supported for native compressed upload by state's live GL context, or SIZE_MAX when none is supported. Candidates are borrowed UTF-8 strings. A refused state, NULL candidates, NULL or invalid UTF-8 entries and unknown formats do not reach GL; invalid entries are skipped. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current). A Rust panic is contained and returns SIZE_MAX."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_select_gl_compressed_texture_format(state: *mut flight_sdk::GlRenderState, candidates: *const *const std::ffi::c_char, candidates_len: usize) -> usize {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return usize::MAX;
    };
    if candidates.is_null() || candidates_len > isize::MAX as usize / std::mem::size_of::<*const std::ffi::c_char>() {
        return usize::MAX;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let state = unsafe { &*state };
        let candidates = unsafe { std::slice::from_raw_parts(candidates, candidates_len) };
        let support = flight_sdk::detect_gl_compressed_texture_support(&state.gl);
        return flight_sdk::select_gl_compressed_texture_format(
            &support,
            candidates.iter().map(|candidate| unsafe { ffi_c_str(*candidate) }.unwrap_or_default()),
        ).unwrap_or(usize::MAX);
    }))
    .unwrap_or(usize::MAX);
}"#,
    },
    HostWrapper {
        name: "flight_upload_gl_compressed_image",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates and binds one temporary GL texture, then dispatches state's registered compressed-texture uploader for resource in linear or sRGB space. Returns true only when an uploader is registered, it accepts the resource, and GL reports no upload error. The active texture unit and its 2D binding are restored and the temporary texture is deleted before return. A refused state or NULL resource returns false without reaching GL. The resource is borrowed for this call only. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current). A Rust panic is contained and returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_upload_gl_compressed_image(state: *mut flight_sdk::GlRenderState, resource: *const std::ffi::c_void, srgb: bool) -> bool {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(resource) = (unsafe { (resource as *const flight_sdk::Ref<flight_sdk::CompressedImageResource>).as_ref() }) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let state = unsafe { &*state };
        let Some(upload) = state.gl_registries.compressed_texture_upload else {
            return false;
        };
        let gl = &*state.gl;
        let (unit, binding) = unsafe {
            (
                glow::HasContext::get_parameter_i32(gl, glow::ACTIVE_TEXTURE) as u32,
                glow::HasContext::get_parameter_texture(gl, glow::TEXTURE_BINDING_2D),
            )
        };
        let Ok(texture) = (unsafe { glow::HasContext::create_texture(gl) }) else {
            return false;
        };
        for _ in 0..8 {
            if unsafe { glow::HasContext::get_error(gl) } == glow::NO_ERROR {
                break;
            }
        }
        // The scratch texture never becomes a renderer texture realization.
        unsafe { glow::HasContext::bind_texture(gl, glow::TEXTURE_2D, Some(texture)); }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let color_space = if srgb {
                flight_sdk::TextureColorSpace::Srgb
            } else {
                flight_sdk::TextureColorSpace::Linear
            };
            let resource = resource.read().unwrap_or_else(std::sync::PoisonError::into_inner);
            let uploaded = upload(gl, &resource, state.gl_registries.compressed_texture_decoder, color_space);
            let clean = unsafe { glow::HasContext::get_error(gl) } == glow::NO_ERROR;
            return uploaded && clean;
        }));
        unsafe {
            glow::HasContext::active_texture(gl, unit);
            glow::HasContext::bind_texture(gl, glow::TEXTURE_2D, binding);
            glow::HasContext::delete_texture(gl, texture);
        }
        return result.unwrap_or(false);
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_apply_registered_gl_effect",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Looks up kind in state's GL effect registry and synchronously invokes that runner with the borrowed source, distinct destination and EffectRef. The backend owns a fresh intermediate-target pool for the call and destroys every pooled GL target before returning. Returns true only when both targets belong to state's live SDL GL host, no render pass is open, the runner completes, and GL reports no error. The call does not clear either caller target and retains no argument. NULL, invalid UTF-8, missing registration, aliased targets, refused or cross-host handles and a contained panic return false without dispatch. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current)."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_apply_registered_gl_effect(
    state: *mut flight_sdk::GlRenderState,
    kind: *const std::ffi::c_char,
    source: *mut flight_sdk::GlTextureRenderTarget,
    destination: *mut flight_sdk::GlTextureRenderTarget,
    effect: *const std::ffi::c_void,
) -> bool {
    let (state_token, source_token, destination_token) =
        (state.addr(), source.addr(), destination.addr());
    let Some(kind) = (unsafe { ffi_c_str(kind) }) else {
        return false;
    };
    let Some(effect) = (unsafe { (effect as *const flight_sdk::EffectRef).as_ref() }) else {
        return false;
    };
    let (Some(state), Some(source), Some(destination)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_texture_render_target(source),
        ffi_resolve_sdl_gl_texture_render_target(destination),
    ) else {
        return false;
    };
    let (Some(state_host), Some(source_host), Some(destination_host)) = (
        ffi_get_sdl_gl_object_host(state_token),
        ffi_get_sdl_gl_object_host(source_token),
        ffi_get_sdl_gl_object_host(destination_token),
    ) else {
        return false;
    };
    if source_token == destination_token
        || state_host != source_host
        || state_host != destination_host
        || ffi_has_sdl_gl_open_pass(state_token)
    {
        return false;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let effect = effect.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        return flight_sdk::apply_registered_gl_effect(
            unsafe { &mut *state }, kind, unsafe { &*source }, unsafe { &*destination },
            &*effect, None, None,
        );
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_apply_registered_gl_effect_with_attachments",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Looks up kind in state's GL effect registry and synchronously invokes that runner with the borrowed source, distinct destination, EffectRef and optional scene depth and velocity textures. Each non-NULL attachment must belong to state's live SDL GL host, remain live for the call and not be destination's color texture. The backend owns a fresh intermediate-target pool for the call and destroys every pooled GL target before returning. Returns true only when the targets and attachments are valid, no render pass is open, the runner completes, and GL reports no error. The call does not clear either caller target and retains no argument. NULL required arguments, invalid UTF-8, missing registration, aliased targets, refused or cross-host handles and a contained panic return false without dispatch. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current)."]
#[doc = "flight-ffi nullable|scene_depth_texture,scene_velocity_texture"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_apply_registered_gl_effect_with_attachments(
    state: *mut flight_sdk::GlRenderState,
    kind: *const std::ffi::c_char,
    source: *mut flight_sdk::GlTextureRenderTarget,
    destination: *mut flight_sdk::GlTextureRenderTarget,
    effect: *const std::ffi::c_void,
    scene_depth_texture: *const FfiGlTextureHandle,
    scene_velocity_texture: *const FfiGlTextureHandle,
) -> bool {
    let (state_token, source_token, destination_token) =
        (state.addr(), source.addr(), destination.addr());
    let Some(kind) = (unsafe { ffi_c_str(kind) }) else {
        return false;
    };
    let Some(effect) = (unsafe { (effect as *const flight_sdk::EffectRef).as_ref() }) else {
        return false;
    };
    let (Some(state), Some(source), Some(destination)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_texture_render_target(source),
        ffi_resolve_sdl_gl_texture_render_target(destination),
    ) else {
        return false;
    };
    let (Some(state_host), Some(source_host), Some(destination_host)) = (
        ffi_get_sdl_gl_object_host(state_token),
        ffi_get_sdl_gl_object_host(source_token),
        ffi_get_sdl_gl_object_host(destination_token),
    ) else {
        return false;
    };
    if source_token == destination_token
        || state_host != source_host
        || state_host != destination_host
        || ffi_has_sdl_gl_open_pass(state_token)
    {
        return false;
    }
    let scene_depth_texture = if scene_depth_texture.is_null() {
        None
    } else {
        let Some(texture) = ffi_resolve_sdl_gl_native_texture(scene_depth_texture) else {
            return false;
        };
        if ffi_get_sdl_gl_object_host(scene_depth_texture.addr()) != Some(state_host)
        {
            return false;
        }
        Some(texture)
    };
    let scene_velocity_texture = if scene_velocity_texture.is_null() {
        None
    } else {
        let Some(texture) = ffi_resolve_sdl_gl_native_texture(scene_velocity_texture) else {
            return false;
        };
        if ffi_get_sdl_gl_object_host(scene_velocity_texture.addr()) != Some(state_host)
        {
            return false;
        }
        Some(texture)
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let effect = effect.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        return flight_sdk::apply_registered_gl_effect(
            unsafe { &mut *state }, kind, unsafe { &*source }, unsafe { &*destination },
            &*effect, scene_depth_texture, scene_velocity_texture,
        );
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_register_gl_quad_material_renderer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Binds the built-in GL 2D quad material renderer renderer to the material kind kind on state, replacing any renderer the kind had. A refused state, a NULL or non-UTF-8 kind, or a renderer that is not a built-in GL quad material renderer leaves state unchanged. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_gl_quad_material_renderer(state: *mut flight_sdk::GlRenderState, kind: *const std::ffi::c_char, renderer: *const FfiBuiltinGlQuadMaterialRenderer) {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return;
    };
    if kind.is_null() {
        return;
    }
    let Ok(kind) = unsafe { std::ffi::CStr::from_ptr(kind) }.to_str() else {
        return;
    };
    let Some(renderer) = ffi_resolve_gl_quad_material_renderer(renderer) else {
        return;
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::register_gl_quad_material_renderer(unsafe { &mut *state }, kind.to_string(), renderer)));
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_quad_material_renderer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the built-in GL 2D quad material renderer bound to the material kind kind on state, borrowed, or NULL when the kind is unbound, bound to a renderer that is not a built-in, the kind is NULL or not UTF-8, or the state is refused. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|borrowed|the process remains alive"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_quad_material_renderer(state: *mut flight_sdk::GlRenderState, kind: *const std::ffi::c_char) -> *const FfiBuiltinGlQuadMaterialRenderer {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null();
    };
    if kind.is_null() {
        return std::ptr::null();
    }
    let Ok(kind) = unsafe { std::ffi::CStr::from_ptr(kind) }.to_str() else {
        return std::ptr::null();
    };
    let kind = kind.to_string();
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ffi_borrow_builtin_gl_quad_material_renderer(flight_sdk::get_gl_quad_material_renderer(unsafe { &*state }, &kind)))).unwrap_or(std::ptr::null());
}"#,
    },
    HostWrapper {
        name: "flight_resolve_gl_quad_material_renderer__material_fields",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the built-in GL 2D quad material renderer state draws the material fields material with, borrowed: the renderer bound to its kind, or the state's default when material is NULL. NULL when that renderer is not a built-in or the state is refused. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|borrowed|the process remains alive"]
#[doc = "flight-ffi nullable|material"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resolve_gl_quad_material_renderer__material_fields(state: *mut flight_sdk::GlRenderState, material: *const flight_sdk::MaterialFields) -> *const FfiBuiltinGlQuadMaterialRenderer {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null();
    };
    let material = unsafe { material.as_ref() }.map(|material| return material as &dyn flight_sdk::Material);
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ffi_borrow_builtin_gl_quad_material_renderer(flight_sdk::resolve_gl_quad_material_renderer(unsafe { &mut *state }, material)))).unwrap_or(std::ptr::null());
}"#,
    },
    HostWrapper {
        name: "flight_resolve_gl_quad_material_renderer__shaded_material",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the built-in GL 2D quad material renderer state draws the shaded material material with, borrowed: the renderer bound to its kind, or the state's default when material is NULL. NULL when that renderer is not a built-in or the state is refused. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|borrowed|the process remains alive"]
#[doc = "flight-ffi nullable|material"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resolve_gl_quad_material_renderer__shaded_material(state: *mut flight_sdk::GlRenderState, material: *const flight_sdk::ShadedMaterial) -> *const FfiBuiltinGlQuadMaterialRenderer {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null();
    };
    let material = unsafe { material.as_ref() }.map(|material| return material as &dyn flight_sdk::Material);
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ffi_borrow_builtin_gl_quad_material_renderer(flight_sdk::resolve_gl_quad_material_renderer(unsafe { &mut *state }, material)))).unwrap_or(std::ptr::null());
}"#,
    },
    HostWrapper {
        name: "flight_resolve_gl_quad_material_renderer__standard_material",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the built-in GL 2D quad material renderer state draws the standard material material with, borrowed: the renderer bound to its kind, or the state's default when material is NULL. NULL when that renderer is not a built-in or the state is refused. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|borrowed|the process remains alive"]
#[doc = "flight-ffi nullable|material"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resolve_gl_quad_material_renderer__standard_material(state: *mut flight_sdk::GlRenderState, material: *const flight_sdk::StandardMaterial) -> *const FfiBuiltinGlQuadMaterialRenderer {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null();
    };
    let material = unsafe { material.as_ref() }.map(|material| return material as &dyn flight_sdk::Material);
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ffi_borrow_builtin_gl_quad_material_renderer(flight_sdk::resolve_gl_quad_material_renderer(unsafe { &mut *state }, material)))).unwrap_or(std::ptr::null());
}"#,
    },
    HostWrapper {
        name: "flight_render_gl_scene3d",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Renders the 3D scene under source with camera and lights into pass, the open pass of state, optionally drawing to target, a screen or texture render target handle (NULL draws to the pass's own target). The forward light list is computed for the call; C passes none. Does nothing for a refused state, pass or target, a pass that is not the state's open pass, or a NULL source, camera or lights. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|target"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_render_gl_scene3d(state: *mut flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass, target: *mut std::ffi::c_void, source: *const FlightNode, camera: *const flight_sdk::Camera3D, lights: *const flight_sdk::Scene3DLights) {
    let Some((state, pass)) = ffi_resolve_sdl_gl_render_call(state, pass) else {
        return;
    };
    let target = if target.is_null() {
        None
    } else {
        let Some(target) = ffi_resolve_sdl_gl_any_render_target(target) else {
            return;
        };
        Some(target)
    };
    let (Some(camera), Some(lights)) = (unsafe { camera.as_ref() }, unsafe { lights.as_ref() }) else {
        return;
    };
    let Some(ffi_node_source) = (unsafe { ffi_node_handle(source) }) else {
        return;
    };
    let node_source = ffi_node_source.node.clone();
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::render_gl_scene3d(unsafe { &mut *state }, unsafe { &*pass }, target.map(|target| return unsafe { &mut *target }), &node_source, camera, lights, None);
    }));
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_render_state",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a GL render state over the host's GL context and lends it as a handle. options configures it and is only read (NULL takes the defaults): pass the owned options from flight_gl_scene2d_render_preset or flight_gl_scene3d_render_preset and free them with flight_free_gl_render_state_options when done. Returns NULL for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_state|flight_sdk::GlRenderState"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_render_state(host: *mut FfiGlContextHandle, options: *const flight_sdk::GlRenderStateOptions) -> *mut flight_sdk::GlRenderState {
    let options = unsafe { options.as_ref() };
    let Some((token, state)) = ffi_with_ready_sdl_gl_host(host, |entry| {
        let context_state = std::rc::Rc::clone(&entry.context_state);
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::create_gl_render_state(context_state, options))).ok();
    })
    .flatten()
    .map(|state| return (host.addr(), state)) else {
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(token, FFI_SDL_GL_RENDER_STATE_TOKEN_TAG, state));
}"#,
    },
    HostWrapper {
        name: "flight_with_gl_custom_draw",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Flushes the innermost active Flight pass on this SDL GL state and calls callback_fn(callback_ctx) on its current context. Flight restores tracked GL state and invalidates the binding cache on return. The callback may draw using its own GL resources. It must preserve Flight-owned resource objects and restore any GL state outside Flight's tracked bracket. GL owner operations are refused during the loan. The callback is synchronous and cannot unwind or jump across the call. Outside the state's active pass, with an invalid state or callback, or on a contained Rust panic, returns false. Otherwise returns the callback result."]
#[doc = "flight-ffi nullable|callback_ctx"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_with_gl_custom_draw(state: *mut flight_sdk::GlRenderState, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void) -> bool>, callback_ctx: *mut std::ffi::c_void) -> bool {
    let Some(host) = ffi_get_sdl_gl_object_host(state.addr()) else {
        return false;
    };
    let (Some(state), Some(callback_fn)) = (ffi_resolve_sdl_gl_render_state(state), callback_fn) else {
        return false;
    };
    let Some(_callback_scope) = FfiSdlGlCallbackScope::enter(host) else {
        return false;
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(draw) = flight_sdk::begin_gl_custom_draw(unsafe { &mut *state }) else {
            return false;
        };
        let result = callback_fn(callback_ctx);
        flight_sdk::end_gl_custom_draw(draw);
        result
    })).unwrap_or(false)
}"#,
    },
    HostWrapper {
        name: "flight_begin_gl_custom_draw",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Opens an explicit custom draw on the active pass of this SDL GL render state and returns an owned draw token; release it with flight_free_gl_custom_draw. Flight flushes the pass's queued draws first. Commands on the token are checked as they are recorded, against the context's limits and the pass target's extent, and are drawn in order when flight_end_gl_custom_draw replays them into the same pass, inside Flight's saved and restored GL state. Outside an active pass, with an invalid state, inside a custom draw callback or on a contained Rust panic, returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_custom_draw|FfiGlCustomDraw"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_gl_custom_draw(state: *mut flight_sdk::GlRenderState) -> *mut FfiGlCustomDraw {
    let (Some(host), Some(resolved)) = (ffi_get_sdl_gl_object_host(state.addr()), ffi_resolve_sdl_gl_render_state(state)) else {
        return std::ptr::null_mut();
    };
    let recorder = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let draw = flight_sdk::begin_gl_custom_draw(unsafe { &mut *resolved })?;
        let recorder = flight_sdk::create_gl_custom_draw_recorder(&draw);
        flight_sdk::end_gl_custom_draw(draw);
        Some(recorder)
    }))
    .ok()
    .flatten();
    let Some(recorder) = recorder else {
        return std::ptr::null_mut();
    };
    let entry = FfiGlCustomDrawEntry { ended: false, recorder, state: state.addr() };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host, FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG, entry));
}"#,
    },
    HostWrapper {
        name: "flight_draw_gl_custom",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records a non-indexed draw of vertex_count vertices from first_vertex and instance_count instances from first_instance and returns true. A pipeline must be recorded, and a vertex buffer at every slot it declares that holds every vertex or instance it reads. A NULL, forged, stale, other-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_gl_custom(draw: *mut FfiGlCustomDraw, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::draw_gl_custom_draw_recorder(recorder, vertex_count, instance_count, first_vertex, first_instance)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_draw_gl_custom_batch",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records a batch of range_count non-indexed draws and returns true. ranges holds four uint32 values per draw: vertex_count, instance_count, first_vertex, first_instance. The bound state is checked once and every draw as flight_draw_gl_custom checks it; one refused draw refuses the whole batch. dynamic_offsets is NULL with offset_count 0, or holds one offset per recorded uniform buffer (ascending binding order) for every draw, added to that buffer's offset before the draw, which keeps it aligned and inside the buffer. An empty batch returns true. A NULL, forged, stale, other-thread or ended token, a NULL array with a non-zero count, or a batch those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_gl_custom_batch(draw: *mut FfiGlCustomDraw, ranges: *const u32, range_count: usize, dynamic_offsets: *const u32, offset_count: usize) -> bool {
    let Some(values) = range_count.checked_mul(4).and_then(|len| unsafe { ffi_gl_custom_u32_slice(ranges, len) }) else {
        return false;
    };
    let Some(offsets) = (unsafe { ffi_gl_custom_u32_slice(dynamic_offsets, offset_count) }) else {
        return false;
    };
    let draws: Vec<flight_sdk::GlCustomDrawRange> = values
        .chunks_exact(4)
        .map(|value| flight_sdk::GlCustomDrawRange { vertex_count: value[0], instance_count: value[1], first_vertex: value[2], first_instance: value[3] })
        .collect();
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::draw_gl_custom_draw_recorder_batch(recorder, &draws, offsets)).unwrap_or(false);
}

/// Borrows `len` u32 values from C, or an empty slice for a NULL pointer with length 0; a NULL
/// pointer with a non-zero length is refused.
unsafe fn ffi_gl_custom_u32_slice<'a>(values: *const u32, len: usize) -> Option<&'a [u32]> {
    if len == 0 {
        return Some(&[]);
    }
    if values.is_null() || len > isize::MAX as usize / 4 {
        return None;
    }
    // SAFETY: C passes `len` readable, aligned u32 values that outlive this call.
    return Some(unsafe { std::slice::from_raw_parts(values, len) });
}"#,
    },
    HostWrapper {
        name: "flight_draw_gl_custom_indexed",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records an indexed draw of index_count indices from first_index, each offset by base_vertex, and instance_count instances from first_instance and returns true. Besides the checks of flight_draw_gl_custom, an index buffer must be recorded that holds every index read, and every vertex an index selects must lie inside the vertex buffers; the indices are checked again against the buffer's contents when the draw ends. A NULL, forged, stale, other-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_gl_custom_indexed(draw: *mut FfiGlCustomDraw, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::draw_gl_custom_draw_recorder_indexed(recorder, index_count, instance_count, first_index, base_vertex, first_instance)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_draw_gl_custom_indexed_batch",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records a batch of range_count indexed draws and returns true. ranges holds five uint32 values per draw: index_count, instance_count, first_index, base_vertex (the bits of an int32), first_instance. The bound state is checked once and every draw as flight_draw_gl_custom_indexed checks it, including the vertices its indices select; one refused draw refuses the whole batch, and the indices are checked again when the draw ends. dynamic_offsets follows flight_draw_gl_custom_batch. An empty batch returns true. A NULL, forged, stale, other-thread or ended token, a NULL array with a non-zero count, or a batch those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_gl_custom_indexed_batch(draw: *mut FfiGlCustomDraw, ranges: *const u32, range_count: usize, dynamic_offsets: *const u32, offset_count: usize) -> bool {
    let Some(values) = range_count.checked_mul(5).and_then(|len| unsafe { ffi_gl_custom_u32_slice(ranges, len) }) else {
        return false;
    };
    let Some(offsets) = (unsafe { ffi_gl_custom_u32_slice(dynamic_offsets, offset_count) }) else {
        return false;
    };
    let draws: Vec<flight_sdk::GlCustomIndexedDrawRange> = values
        .chunks_exact(5)
        .map(|value| flight_sdk::GlCustomIndexedDrawRange { index_count: value[0], instance_count: value[1], first_index: value[2], base_vertex: value[3] as i32, first_instance: value[4] })
        .collect();
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::draw_gl_custom_draw_recorder_indexed_batch(recorder, &draws, offsets)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_end_gl_custom_draw",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Replays the commands recorded on a custom draw token into a custom draw on the pass it was opened on, then restores Flight's GL state, and returns whether every command was drawn. The token stays owned and accepts no more commands. A command whose buffer was rewritten so its check now fails is skipped. A NULL, forged, stale, other-thread or already ended token, a state whose pass has ended or changed, or a contained Rust panic returns false and draws nothing more."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_gl_custom_draw(draw: *mut FfiGlCustomDraw) -> bool {
    let Some(entry) = ffi_resolve_sdl_gl_object::<FfiGlCustomDrawEntry>(draw.addr(), FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG) else {
        return false;
    };
    let entry = unsafe { &mut *entry };
    if entry.ended {
        return false;
    }
    entry.ended = true;
    let Some(state) = ffi_resolve_sdl_gl_render_state(std::ptr::without_provenance(entry.state)) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(mut custom) = flight_sdk::begin_gl_custom_draw(unsafe { &mut *state }) else {
            return false;
        };
        let encoded = flight_sdk::encode_gl_custom_draw_recorder(&mut custom, &mut entry.recorder);
        flight_sdk::end_gl_custom_draw(custom);
        encoded
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_custom_draw",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Releases a custom draw token without drawing what it recorded. NULL, forged, stale and other-thread tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_custom_draw(draw: *mut FfiGlCustomDraw) {
    ffi_release_sdl_gl_object(draw.addr(), FFI_SDL_GL_CUSTOM_DRAW_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_blend_constant",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records the colour the constant blend factors read for later draws and returns true. Flight sets no blend constant of its own and resets it to zero when the draw ends. A NULL, forged, stale, other-thread or ended token or a non-finite channel returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_blend_constant(draw: *mut FfiGlCustomDraw, red: f32, green: f32, blue: f32, alpha: f32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_blend_constant(recorder, red, green, blue, alpha)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_index_buffer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records buffer from offset as the index buffer of later indexed draws and returns true. format is 0 Uint16 or 1 Uint32. buffer needs index usage and offset is aligned to the index size inside it. A NULL, forged, stale, other-thread or ended token, a NULL or released buffer, an unknown format or a bad offset returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_index_buffer(draw: *mut FfiGlCustomDraw, buffer: *const flight_sdk::GlCustomBuffer, format: u32, offset: u64) -> bool {
    let format = match format {
        0 => flight_sdk::GlCustomIndexFormat::Uint16,
        1 => flight_sdk::GlCustomIndexFormat::Uint32,
        _ => return false,
    };
    let Some(buffer) = ffi_resolve_sdl_gl_custom_buffer(buffer) else {
        return false;
    };
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_index_buffer(recorder, unsafe { &*buffer }, format, offset)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_pipeline",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records pipeline's program and fixed-function state for later draws and returns true. A NULL, forged, stale, other-thread or ended token, or a NULL or released pipeline, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_pipeline(draw: *mut FfiGlCustomDraw, pipeline: *const flight_sdk::GlCustomRenderPipeline) -> bool {
    let Some(pipeline) = ffi_resolve_sdl_gl_custom_render_pipeline(pipeline) else {
        return false;
    };
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_pipeline(recorder, unsafe { &*pipeline })).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_scissor_rect",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records a scissor rectangle in physical pixels from the target's top-left corner for later draws and returns true. It must lie inside the pass target and replaces the scissor of the clip the draw sits inside; Flight restores its own scissor when the draw ends. A NULL, forged, stale, other-thread or ended token or a rectangle outside the target returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_scissor_rect(draw: *mut FfiGlCustomDraw, x: u32, y: u32, width: u32, height: u32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_scissor_rect(recorder, x, y, width, height)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_stencil_reference",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records the stencil reference later draws compare against and replace with, and returns true. Only a draw on a caller-owned target with a stencil attachment and no active clip takes one; in Flight's own pass the reference is the clip's. A NULL, forged, stale, other-thread or ended token, a draw that takes no reference, or a reference above 255 returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_stencil_reference(draw: *mut FfiGlCustomDraw, reference: u32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_stencil_reference(recorder, reference)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records view sampled through sampler at texture unit unit for later draws and returns true. unit is under the context's combined texture unit limit. A NULL, forged, stale, other-thread or ended token, a NULL or released view or sampler, or a unit past the limit returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_texture(draw: *mut FfiGlCustomDraw, unit: u32, view: *const flight_sdk::GlCustomTextureView, sampler: *const flight_sdk::GlCustomSampler) -> bool {
    let (Some(view), Some(sampler)) = (ffi_resolve_sdl_gl_custom_texture_view(view), ffi_resolve_sdl_gl_custom_sampler(sampler)) else {
        return false;
    };
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_texture(recorder, unit, unsafe { &*view }, unsafe { &*sampler })).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_uniform_buffer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records size bytes of buffer from offset at uniform block binding binding for later draws and returns true. buffer needs uniform usage, offset is a multiple of the context's uniform buffer offset alignment and the range lies inside buffer. A NULL, forged, stale, other-thread or ended token, a NULL or released buffer, or a range or binding those checks refuse returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_uniform_buffer(draw: *mut FfiGlCustomDraw, binding: u32, buffer: *const flight_sdk::GlCustomBuffer, offset: u64, size: u64) -> bool {
    let Some(buffer) = ffi_resolve_sdl_gl_custom_buffer(buffer) else {
        return false;
    };
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_uniform_buffer(recorder, binding, unsafe { &*buffer }, offset, size)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_vertex_buffer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records buffer from offset at vertex buffer slot for later draws and returns true. buffer needs vertex usage, offset is a multiple of 4 inside it, and slot is under the context's vertex attribute limit. A NULL, forged, stale, other-thread or ended token, a NULL or released buffer, or a bad slot or offset returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_vertex_buffer(draw: *mut FfiGlCustomDraw, slot: u32, buffer: *const flight_sdk::GlCustomBuffer, offset: u64) -> bool {
    let Some(buffer) = ffi_resolve_sdl_gl_custom_buffer(buffer) else {
        return false;
    };
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_vertex_buffer(recorder, slot, unsafe { &*buffer }, offset)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_custom_draw_viewport",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Records a viewport in physical pixels from the target's top-left corner, with a depth range, for later draws and returns true. The size is positive and finite and 0 <= min_depth <= max_depth <= 1; Flight restores its own viewport and depth range when the draw ends. A NULL, forged, stale, other-thread or ended token or an out-of-range viewport returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_custom_draw_viewport(draw: *mut FfiGlCustomDraw, x: f32, y: f32, width: f32, height: f32, min_depth: f32, max_depth: f32) -> bool {
    return ffi_with_gl_custom_draw_recorder(draw, |recorder| flight_sdk::set_gl_custom_draw_recorder_viewport(recorder, x, y, width, height, min_depth, max_depth)).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_register_gl_custom_node_renderer",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Binds a draw callback to a copied node kind in this SDL GL render state. The scene calls callback_fn(callback_ctx) at the node's draw position in the active pass, after flushing queued geometry. The callback may issue GL commands on the current context using its own resources. It must preserve Flight-owned objects and restore state outside Flight's tracked GL bindings. Each accepted registration owns one separately releasable hold on callback_ctx until its last registration snapshot or in-flight draw drops it, then calls release_fn once if provided. Sharing a context among registrations requires one hold per registration. Invalid inputs leave ownership with the caller. If Rust panics after accepting the context, release_fn can still run even though the call reports failure. Draw and release callbacks run on the GL owner's creator thread, with GL owner reentry refused. Callbacks must return normally. Registration fails for a NULL callback, invalid kind or state, an open pass, or a contained Rust panic."]
#[doc = "flight-ffi nullable|callback_ctx"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_gl_custom_node_renderer(state: *mut flight_sdk::GlRenderState, kind: *const std::ffi::c_char, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(host) = ffi_get_sdl_gl_object_host(state.addr()) else {
        return false;
    };
    if ffi_has_sdl_gl_open_pass(state.addr()) {
        return false;
    }
    let (Some(state), Some(kind), Some(callback)) =
        (ffi_resolve_sdl_gl_render_state(state), unsafe { ffi_c_str(kind) }, callback_fn)
    else {
        return false;
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let renderer = FfiSdlGlCustomRenderer { host, callback, ctx: callback_ctx as usize, release: release_fn };
        flight_sdk::register_gl_custom_node_renderer(
            unsafe { &mut *state },
            kind.to_owned(),
            std::sync::Arc::new(move |_, _| renderer.draw()),
        );
    })).is_ok()
}"#,
    },
    HostWrapper {
        name: "flight_with_gl_render_state",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Saves state's tracked GL bindings and capabilities, calls callback_fn(callback_ctx) synchronously exactly once, then restores the saved state even when callback_fn returns false. callback_fn may issue raw GL commands on the current context, but while it runs Flight refuses every GL owner operation, including host, state, target and pass operations; SDL window operations outside the GL owner are not part of this bracket. callback_fn must not call a non-local jump or let a foreign exception cross the callback boundary. callback_ctx remains caller-owned and may be NULL. Returns callback_fn's value after restoration, or false for a NULL callback, refused state, nested callback, or contained Rust panic. The callback runs only on the GL owner's creator thread with its context current."]
#[doc = "flight-ffi nullable|callback_ctx"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_with_gl_render_state(state: *mut flight_sdk::GlRenderState, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void) -> bool>, callback_ctx: *mut std::ffi::c_void) -> bool {
    let Some(host) = ffi_get_sdl_gl_object_host(state.addr()) else {
        return false;
    };
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(callback_fn) = callback_fn else {
        return false;
    };
    let Some(_callback_scope) = FfiSdlGlCallbackScope::enter(host) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return flight_sdk::with_gl_render_state(unsafe { &mut *state }, |_| return callback_fn(callback_ctx));
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_render_texture_descriptor_list",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Creates an empty owned descriptor list for flight_with_gl_render_textures. Append borrowed descriptors in lease order, then release the list with flight_free_gl_render_texture_descriptor_list."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_texture_descriptor_list|FfiGlRenderTextureDescriptorList"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_render_texture_descriptor_list() -> *mut FfiGlRenderTextureDescriptorList {
    return Box::into_raw(Box::new(FfiGlRenderTextureDescriptorList {
        descriptors: Vec::new(),
    }));
}"#,
    },
    HostWrapper {
        name: "flight_append_gl_render_texture_descriptor_list",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Appends a copy of descriptor to an owned GL render-texture descriptor list and returns true. NULL inputs return false without changing the list."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_gl_render_texture_descriptor_list(list: *mut FfiGlRenderTextureDescriptorList, descriptor: *const flight_sdk::RenderTargetDescriptor) -> bool {
    let (Some(list), Some(descriptor)) = (unsafe { list.as_mut() }, unsafe { descriptor.as_ref() }) else {
        return false;
    };
    list.descriptors.push(descriptor.clone());
    return true;
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_render_texture_descriptor_list",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases an owned GL render-texture descriptor list. NULL is ignored."]
#[doc = "flight-ffi nullable|list"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_render_texture_descriptor_list(list: *mut FfiGlRenderTextureDescriptorList) {
    if !list.is_null() {
        unsafe { drop(Box::from_raw(list)); }
    }
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_render_texture_lease_list",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases an owned GL render-texture lease list delivered to a flight_with_gl_render_textures callback. The Texture2D refs the list holds are shared clones only; freeing the list never changes the pool lease. NULL is ignored."]
#[doc = "flight-ffi nullable|list"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_render_texture_lease_list(list: *mut FfiGlRenderTextureLeaseList) {
    if !list.is_null() {
        unsafe { drop(Box::from_raw(list)); }
    }
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_render_texture_lease_list_item",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Returns a fresh owned clone of the Texture2D ref at index, released with flight_free_texture2_d_ref, or NULL for a NULL list or out-of-range index. The clone describes a live pool lease only until the flight_with_gl_render_textures callback returns."]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture2_d_ref|flight_sdk::Ref<flight_sdk::Texture2D>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_render_texture_lease_list_item(list: *const FfiGlRenderTextureLeaseList, index: usize) -> *mut flight_sdk::Ref<flight_sdk::Texture2D> {
    let Some(texture) = (unsafe { list.as_ref() }).and_then(|list| list.textures.get(index)) else {
        return std::ptr::null_mut();
    };
    return Box::into_raw(Box::new(texture.clone()));
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_render_texture_lease_list_len",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Returns the number of Texture2D refs in an owned GL render-texture lease list, or zero for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_render_texture_lease_list_len(list: *const FfiGlRenderTextureLeaseList) -> usize {
    return unsafe { list.as_ref() }.map_or(0, |list| list.textures.len());
}"#,
    },
    HostWrapper {
        name: "flight_with_gl_render_textures",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Leases one GL render texture per entry in the borrowed descriptor list, calls complete_fn(callback_ctx, lease_list) synchronously exactly once, then releases every lease before returning even when complete_fn returns false. lease_list is an owned list transferred to complete_fn and released with flight_free_gl_render_texture_lease_list; its item getter returns fresh owned Ref<Texture2D> clones. Items describe live leases only during the callback; retaining an item keeps its allocation alive but not its pool lease. While complete_fn runs Flight refuses every GL owner operation, including state, pool, host, nested bracket and GL render operations; generic non-GL Texture2D operations remain available through item clones. descriptors and callback_ctx remain caller-owned; callback_ctx may be NULL. NULL required inputs, foreign state and pool handles, a state with an open pass, nested callback, an SDK lease error or a contained Rust panic returns false. A non-local jump or foreign exception must not cross complete_fn."]
#[doc = "flight-ffi ownership|owned-callback|flight_free_gl_render_texture_lease_list|FfiGlRenderTextureLeaseList"]
#[doc = "flight-ffi nullable|callback_ctx"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_with_gl_render_textures(
    state: *const flight_sdk::GlRenderState,
    pool: *mut flight_sdk::GlRenderTexturePool,
    descriptors: *const FfiGlRenderTextureDescriptorList,
    complete_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut FfiGlRenderTextureLeaseList) -> bool>,
    callback_ctx: *mut std::ffi::c_void,
) -> bool {
    let Some(complete_fn) = complete_fn else {
        return false;
    };
    let Some(descriptors) = (unsafe { descriptors.as_ref() }) else {
        return false;
    };
    let state_token = state.addr();
    let pool_token = pool.addr();
    let (Some(state), Some(pool)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_render_texture_pool(pool),
    ) else {
        return false;
    };
    let (Some(state_host), Some(pool_host)) = (
        ffi_get_sdl_gl_object_host(state_token),
        ffi_get_sdl_gl_object_host(pool_token),
    ) else {
        return false;
    };
    if state_host != pool_host || ffi_has_sdl_gl_open_pass(state_token) {
        return false;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return flight_sdk::with_gl_render_textures(
            unsafe { &*state },
            unsafe { &mut *pool },
            &descriptors.descriptors,
            |textures| {
                let Some(_callback_scope) = FfiSdlGlCallbackScope::enter(state_host) else {
                    return false;
                };
                let lease_list = Box::into_raw(Box::new(FfiGlRenderTextureLeaseList {
                    textures: textures.to_vec(),
                }));
                return complete_fn(callback_ctx, lease_list);
            },
        )
        .unwrap_or(false);
    }))
    .unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_render_into_gl_render_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Renders synchronously into render_texture and calls callback_fn(callback_ctx, pass) exactly once with a callback-scoped GL pass token. callback_fn may pass state and the token together to GL draw wrappers synchronously on this thread. It must not retain the token, access or free state or render_texture outside a draw through the exact pair, or return before every call through the token returns. State-only operations, end, free, nested passes and every use after callback_fn returns are refused. state, render_texture, callback_ctx and clear remain caller-owned; callback_ctx may be NULL. NULL or refused inputs, a state with an open pass, token exhaustion, a callback contract violation detected on return, an SDK render error or a contained Rust panic returns false. A non-local jump or foreign exception must not cross callback_fn."]
#[doc = "flight-ffi nullable|callback_ctx"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_render_into_gl_render_texture(
    state: *mut flight_sdk::GlRenderState,
    render_texture: *mut std::ffi::c_void,
    callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut flight_sdk::GlRenderPass)>,
    callback_ctx: *mut std::ffi::c_void,
    clear: *const flight_sdk::RenderTargetClear,
) -> bool {
    if render_texture.is_null() || callback_fn.is_none() || clear.is_null() {
        return false;
    }
    let state_token = state.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    if ffi_has_sdl_gl_open_pass(state_token) {
        return false;
    }
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return false;
    };
    let render_texture = unsafe {
        &*(render_texture as *const flight_sdk::Ref<flight_sdk::Texture2D>)
    };
    let callback_fn = callback_fn.expect("the callback was checked");
    let mut callback_completed = false;
    let rendered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut render_texture = render_texture
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return flight_sdk::render_into_gl_render_texture(
            unsafe { &mut *state },
            &mut render_texture,
            |callback_state, pass| {
                let Some(scope) = FfiSdlGlScopedPassScope::enter(
                    host,
                    state_token,
                    callback_state,
                    pass as *const flight_sdk::GlRenderPass as *mut flight_sdk::GlRenderPass,
                ) else {
                    return Err("the callback-scoped GL pass could not be issued".to_string());
                };
                callback_fn(
                    callback_ctx,
                    std::ptr::without_provenance_mut(scope.pass_token()),
                );
                callback_completed = scope.close();
                if !callback_completed {
                    return Err("the callback-scoped GL pass did not close".to_string());
                }
                return Ok(());
            },
            unsafe { &*clear },
        );
    }));
    return matches!(rendered, Ok(Ok(()))) && callback_completed;
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_cube_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a cube render target of the given positive finite size from a live SDL GL render state. Options are borrowed for the call, with NULL taking the defaults. The returned target belongs to the same host as the state. Call flight_free_gl_cube_render_target to release it. The host's GL context must be current on its creator thread. Returns NULL for refused inputs, an allocation error, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_cube_render_target|flight_sdk::GlCubeRenderTarget"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_cube_render_target(state: *const flight_sdk::GlRenderState, size: f32, options: *const flight_sdk::GlCubeRenderTargetOptions) -> *mut flight_sdk::GlCubeRenderTarget {
    if !size.is_finite() || size <= 0.0 {
        return std::ptr::null_mut();
    }
    let state_token = state.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return std::ptr::null_mut();
    };
    let options = unsafe { options.as_ref() };
    let Ok(Ok(target)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::create_gl_cube_render_target(unsafe { &*state }, size, options)
    })) else {
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host, FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG, target));
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_cube_render_target",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases the cube render target through its SDL GL host on the creator thread with the context current. NULL, stale, wrong-family and wrong-thread handles are ignored."]
#[doc = "flight-ffi nullable|target"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_cube_render_target(target: *mut flight_sdk::GlCubeRenderTarget) {
    ffi_release_sdl_gl_object(target.addr(), FFI_SDL_GL_CUBE_RENDER_TARGET_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_begin_gl_cube_render_face",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Begins the selected cube face as state's only open pass and returns its owned pass token. state and target must belong to the same live SDL GL host; face is 0 through 5. End it with flight_end_gl_cube_render_face or free it to restore the saved cube-face GL state. Refused, cross-host, already-open, invalid and contained-panic inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_pass|flight_sdk::GlRenderPass"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_gl_cube_render_face(state: *mut flight_sdk::GlRenderState, target: *const flight_sdk::GlCubeRenderTarget, face: i32) -> *mut flight_sdk::GlRenderPass {
    let (state_token, target_token) = (state.addr(), target.addr());
    let (Some(state), Some(target)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_cube_render_target(target),
    ) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return std::ptr::null_mut();
    };
    if ffi_get_sdl_gl_object_host(target_token) != Some(host) || ffi_has_sdl_gl_open_pass(state_token) {
        return std::ptr::null_mut();
    }
    let Ok(Ok(pass)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::begin_gl_cube_render_face(unsafe { &mut *state }, unsafe { &*target }, face)
    })) else {
        return std::ptr::null_mut();
    };
    let pass_token = ffi_lend_sdl_gl_object(host, FFI_SDL_GL_RENDER_PASS_TOKEN_TAG, pass);
    if pass_token == 0 {
        return std::ptr::null_mut();
    }
    let _ = ffi_with_sdl_gl_object_entry(pass_token, |entry| {
        entry.pass_state = state_token;
        entry.pass_owner = target_token;
        entry.pass_kind = FfiSdlGlPassKind::CubeFace;
    });
    let _ = ffi_with_sdl_gl_object_entry(state_token, |entry| {
        entry.open_pass = pass_token;
    });
    return std::ptr::without_provenance_mut(pass_token);
}"#,
    },
    HostWrapper {
        name: "flight_end_gl_cube_render_face",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Ends pass only when it is state's open cube-face child pass, restoring every saved cube-face GL state component. The ended pass remains an owned tombstone released with flight_free_gl_render_pass. Refused, wrong-kind, already-ended and contained-panic inputs return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_gl_cube_render_face(state: *const flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass) -> bool {
    let (state_token, pass_token) = (state.addr(), pass.addr());
    let (Some(state), Some(pass)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_render_pass(pass),
    ) else {
        return false;
    };
    if !ffi_is_sdl_gl_pass_open_on(state_token, pass_token) {
        return false;
    }
    let is_cube_face = ffi_with_sdl_gl_object_entry(pass_token, |entry| {
        entry.pass_kind == FfiSdlGlPassKind::CubeFace && entry.pass_owner != 0
    }) == Some(true);
    if !is_cube_face {
        return false;
    }
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::end_gl_cube_render_face(unsafe { &*state }, unsafe { &*pass })
    }));
    if !matches!(ended, Ok(Ok(()))) {
        return false;
    }
    let _ = ffi_with_sdl_gl_object_entry(state_token, |entry| {
        entry.open_pass = 0;
    });
    return true;
}"#,
    },
    HostWrapper {
        name: "flight_begin_gl_effect_pass",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Begins pipeline's effect scene as state's only open pass and returns its owned pass token. state and pipeline must belong to the same live SDL GL host. clear is optional; color_space is -1 for the default, 0 Linear or 1 Srgb. End it with flight_end_gl_effect_pass or free it to abort the application while closing the scene pass. Refused, cross-host, already-open, invalid and contained-panic inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_pass|flight_sdk::GlRenderPass"]
#[doc = "flight-ffi nullable|clear"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_gl_effect_pass(state: *mut flight_sdk::GlRenderState, pipeline: *mut flight_sdk::GlEffectState, clear: *const flight_sdk::RenderTargetClear, color_space: i32) -> *mut flight_sdk::GlRenderPass {
    let (state_token, pipeline_token) = (state.addr(), pipeline.addr());
    let (Some(state), Some(pipeline), Some(color_space)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_effect_state(pipeline),
        ffi_render_target_color_space(color_space),
    ) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return std::ptr::null_mut();
    };
    if ffi_get_sdl_gl_object_host(pipeline_token) != Some(host) || ffi_has_sdl_gl_open_pass(state_token) {
        return std::ptr::null_mut();
    }
    let Ok(Ok(pass)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::begin_gl_effect_pass(
            unsafe { &mut *state },
            unsafe { &mut *pipeline },
            unsafe { clear.as_ref() },
            color_space,
        )
    })) else {
        return std::ptr::null_mut();
    };
    let pass_token = ffi_lend_sdl_gl_object(host, FFI_SDL_GL_RENDER_PASS_TOKEN_TAG, pass);
    if pass_token == 0 {
        return std::ptr::null_mut();
    }
    let _ = ffi_with_sdl_gl_object_entry(pass_token, |entry| {
        entry.pass_state = state_token;
        entry.pass_owner = pipeline_token;
        entry.pass_kind = FfiSdlGlPassKind::Effect;
    });
    let _ = ffi_with_sdl_gl_object_entry(state_token, |entry| {
        entry.open_pass = pass_token;
    });
    return std::ptr::without_provenance_mut(pass_token);
}"#,
    },
    HostWrapper {
        name: "flight_end_gl_effect_pass",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Ends state's open effect child pass, applies its copied operation handles and presents the result. operation kind 0 names an AdjustmentRef and kind 1 an EffectRef; handles are borrowed and cloned. pipeline must be the exact live host token passed to begin. The ended pass remains an owned tombstone released with flight_free_gl_render_pass. Invalid arrays, wrong-kind, foreign, stale and contained-panic inputs return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_gl_effect_pass(state: *mut flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass, pipeline: *mut flight_sdk::GlEffectState, operation_kinds: *const u32, operation_values: *const *const std::ffi::c_void, operation_count: usize) -> bool {
    return unsafe { ffi_end_gl_effect_pass(state, pass, pipeline, operation_kinds, operation_values, operation_count, None) };
}"#,
    },
    HostWrapper {
        name: "flight_end_gl_effect_pass_to_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Ends the effect pass as flight_end_gl_effect_pass and presents to a borrowed live texture target from the same device. A NULL target returns false without ending the pass."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_gl_effect_pass_to_target(state: *mut flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass, pipeline: *mut flight_sdk::GlEffectState, operation_kinds: *const u32, operation_values: *const *const std::ffi::c_void, operation_count: usize, target: *const flight_sdk::GlTextureRenderTarget) -> bool {
    if ffi_get_sdl_gl_object_host(state.addr()) != ffi_get_sdl_gl_object_host(target.addr()) {
        return false;
    }
    let Some(target) = ffi_resolve_sdl_gl_texture_render_target(target) else { return false; };
    let Some(target) = (unsafe { target.as_ref() }) else { return false; };
    return unsafe { ffi_end_gl_effect_pass(state, pass, pipeline, operation_kinds, operation_values, operation_count, Some(target)) };
}

unsafe fn ffi_end_gl_effect_pass(state: *mut flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass, pipeline: *mut flight_sdk::GlEffectState, operation_kinds: *const u32, operation_values: *const *const std::ffi::c_void, operation_count: usize, target: Option<&flight_sdk::GlTextureRenderTarget>) -> bool {
    let (state_token, pass_token, pipeline_token) = (state.addr(), pass.addr(), pipeline.addr());
    let Some(values) = (unsafe { ffi_clone_effect_operation_values(operation_kinds, operation_values, operation_count) }) else {
        return false;
    };
    let operations = ffi_gl_effect_operations(&values);
    let (Some(state), Some(pass), Some(pipeline)) = (
        ffi_resolve_sdl_gl_render_state(state),
        ffi_resolve_sdl_gl_render_pass(pass),
        ffi_resolve_sdl_gl_effect_state(pipeline),
    ) else {
        return false;
    };
    if !ffi_is_sdl_gl_pass_open_on(state_token, pass_token) {
        return false;
    }
    let is_effect = ffi_with_sdl_gl_object_entry(pass_token, |entry| {
        entry.pass_kind == FfiSdlGlPassKind::Effect && entry.pass_owner == pipeline_token
    }) == Some(true);
    if !is_effect {
        return false;
    }
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::end_gl_effect_pass_to_target(
            unsafe { &mut *state },
            unsafe { &*pass },
            unsafe { &mut *pipeline },
            &operations,
            target,
        )
    }));
    if !matches!(ended, Ok(Ok(()))) {
        return false;
    }
    let _ = ffi_with_sdl_gl_object_entry(state_token, |entry| {
        entry.open_pass = 0;
    });
    return true;
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_environment_capture_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns a borrowed native texture token for the cube target's environment capture. The target owns the GL texture and must remain live until the token is released; freeing the target first makes the token stale. The token belongs to the target's SDL GL host and is refused on another host or thread, or without its context current."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_texture_handle|FfiGlTextureHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_environment_capture_texture(target: *const flight_sdk::GlCubeRenderTarget) -> *mut FfiGlTextureHandle {
    let target_token = target.addr();
    let Some(target) = ffi_resolve_sdl_gl_cube_render_target(target) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(target_token) else {
        return std::ptr::null_mut();
    };
    let Ok(texture) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::get_gl_environment_capture_texture(unsafe { &*target }))) else {
        return std::ptr::null_mut();
    };
    let value = FfiSdlGlNativeTexture { texture, owner: target_token };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host, FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG, value));
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_texture_render_target_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns a borrowed native texture token for a texture render target's primary color attachment. The target owns the GL texture and must remain live until the token is released; freeing the target first makes the token stale. The token belongs to the target's SDL GL host and is refused on another host or thread, or without its context current."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_texture_handle|FfiGlTextureHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_texture_render_target_texture(target: *const flight_sdk::GlTextureRenderTarget) -> *mut FfiGlTextureHandle {
    let target_token = target.addr();
    let Some(target) = ffi_resolve_sdl_gl_texture_render_target(target) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(target_token) else {
        return std::ptr::null_mut();
    };
    let texture = unsafe { &*target }.texture;
    let value = FfiSdlGlNativeTexture { texture, owner: target_token };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host, FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG, value));
}"#,
    },
    HostWrapper {
        name: "flight_resolve_gl_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Resolves a canonical shared Texture through state and returns its borrowed native GL name as a host-bound token. texture is borrowed and remains caller-owned. The state owns the realization, so it must remain live until the token is released. premultiply below zero and working_color_space -1 mean absent; color space 0 is Linear and 1 is Srgb. Invalid inputs, stale handles and contained panics return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_texture_handle|FfiGlTextureHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resolve_gl_texture(state: *mut flight_sdk::GlRenderState, texture: *const std::ffi::c_void, premultiply: i32, working_color_space: i32) -> *mut FfiGlTextureHandle {
    let state_token = state.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null_mut();
    };
    if texture.is_null() {
        return std::ptr::null_mut();
    }
    let working_color_space = match working_color_space {
        -1 => None,
        0 => Some(flight_sdk::RenderTargetColorSpace::Linear),
        1 => Some(flight_sdk::RenderTargetColorSpace::Srgb),
        _ => return std::ptr::null_mut(),
    };
    let texture = unsafe { &*(texture as *const flight_sdk::Ref<flight_sdk::Texture>) };
    let texture = texture.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Ok(Some(native)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::resolve_gl_texture(unsafe { &mut *state }, &*texture as &dyn flight_sdk::TextureVariant, (premultiply >= 0).then_some(premultiply != 0), working_color_space)
    })) else {
        return std::ptr::null_mut();
    };
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return std::ptr::null_mut();
    };
    let value = FfiSdlGlNativeTexture { texture: native, owner: state_token };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host, FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG, value));
}"#,
    },
    HostWrapper {
        name: "flight_create_external_gl_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Wraps a borrowed native GL texture token as a caller-owned shared Texture2D. state and texture must belong to the same live SDL GL host. The texture token's owner must outlive the external texture's use; dispose it with flight_dispose_external_gl_texture before releasing that owner. options is borrowed and required. Refused or stale inputs and contained panics return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture2_d_ref|flight_sdk::Ref<flight_sdk::Texture2D>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_external_gl_texture(state: *mut flight_sdk::GlRenderState, texture: *const FfiGlTextureHandle, options: *const flight_sdk::CreateExternalTextureOptions) -> *mut std::ffi::c_void {
    let state_token = state.addr();
    let texture_token = texture.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null_mut();
    };
    let (Some(native), Some(options)) = (ffi_resolve_sdl_gl_native_texture(texture), unsafe { options.as_ref() }) else {
        return std::ptr::null_mut();
    };
    if ffi_get_sdl_gl_object_host(state_token) != ffi_get_sdl_gl_object_host(texture_token) {
        return std::ptr::null_mut();
    }
    let Ok(texture) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::create_external_gl_texture(unsafe { &mut *state }, native, options))) else {
        return std::ptr::null_mut();
    };
    let texture: flight_sdk::Ref<flight_sdk::Texture2D> = std::sync::Arc::new(std::sync::RwLock::new(texture));
    return Box::into_raw(Box::new(texture)) as *mut std::ffi::c_void;
}"#,
    },
    HostWrapper {
        name: "flight_register_gl_blend_effect_backdrop",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Registers texture under backdrop_key for the GL blend effect. state and texture must belong to the same live SDL GL host, and the texture token's owner must outlive every effect use. The key is copied. Returns false for NULL, invalid UTF-8, foreign, stale or refused inputs and for contained panics."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_gl_blend_effect_backdrop(state: *const flight_sdk::GlRenderState, backdrop_key: *const std::ffi::c_char, texture: *const FfiGlTextureHandle) -> bool {
    let state_token = state.addr();
    let texture_token = texture.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let (Some(backdrop_key), Some(texture)) = (unsafe { ffi_c_str(backdrop_key) }, ffi_resolve_sdl_gl_native_texture(texture)) else {
        return false;
    };
    if ffi_get_sdl_gl_object_host(state_token) != ffi_get_sdl_gl_object_host(texture_token) {
        return false;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::register_gl_blend_effect_backdrop(unsafe { &*state }, backdrop_key, texture))).is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_set_gl_effect_velocity_texture",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sets pipeline's borrowed velocity texture, or clears it when texture is NULL. A non-NULL token must belong to the pipeline's SDL GL host and its owner must outlive every effect use. Returns false for foreign, stale or refused inputs and for contained panics."]
#[doc = "flight-ffi nullable|texture"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_effect_velocity_texture(pipeline: *mut flight_sdk::GlEffectState, texture: *const FfiGlTextureHandle) -> bool {
    let pipeline_token = pipeline.addr();
    let texture_token = texture.addr();
    let Some(pipeline) = ffi_resolve_sdl_gl_effect_state(pipeline) else {
        return false;
    };
    let texture = if texture.is_null() {
        None
    } else {
        let Some(native) = ffi_resolve_sdl_gl_native_texture(texture) else {
            return false;
        };
        if ffi_get_sdl_gl_object_host(pipeline_token) != ffi_get_sdl_gl_object_host(texture_token) {
            return false;
        }
        Some(native)
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::set_gl_effect_velocity_texture(unsafe { &mut *pipeline }, texture))).is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_texture_handle",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases a borrowed native GL texture token without deleting the GL texture its live owner holds. NULL, stale, wrong-family and wrong-thread handles are ignored."]
#[doc = "flight-ffi nullable|texture"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_texture_handle(texture: *mut FfiGlTextureHandle) {
    ffi_release_sdl_gl_object(texture.addr(), FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_screen_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates the render target for the host window's default framebuffer, width by height device pixels, and lends it as a handle. Returns NULL for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_screen_render_target|flight_sdk::GlScreenRenderTarget"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_screen_render_target(host: *mut FfiGlContextHandle, width: u32, height: u32) -> *mut flight_sdk::GlScreenRenderTarget {
    let Some(target) = ffi_with_ready_sdl_gl_host(host, |entry| {
        let gl = std::rc::Rc::clone(&entry.context_state.gl);
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::create_gl_screen_render_target(gl, width, height))).ok();
    })
    .flatten() else {
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host.addr(), FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG, target));
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_render_view_resources",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a render view over the host's GL context: a render state configured by options and its target, width by height logical pixels at device_pixel_ratio, lent as a handle. options, when not NULL, is owned options from flight_gl_scene2d_render_preset or flight_gl_scene3d_render_preset that this call consumes whatever it returns; target is only read. NULL takes the defaults. Returns NULL for a refused host or when the view cannot be created. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_view_resources|flight_sdk::GlRenderViewResources"]
#[doc = "flight-ffi nullable|options,target"]
#[doc = "ffi-param options: ownership transferred; do not use or free after call"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_render_view_resources(host: *mut FfiGlContextHandle, width: f64, height: f64, device_pixel_ratio: f64, options: *mut flight_sdk::GlRenderStateOptions, target: *const flight_sdk::RenderTargetDescriptor) -> *mut flight_sdk::GlRenderViewResources {
    let options = if options.is_null() { None } else { Some(*unsafe { Box::from_raw(options) }) };
    let target = unsafe { target.as_ref() };
    let Some(resources) = ffi_with_ready_sdl_gl_host(host, |entry| {
        let context_state = std::rc::Rc::clone(&entry.context_state);
        return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::create_gl_render_view_resources(context_state, width, height, device_pixel_ratio, options, target).ok())).ok().flatten();
    })
    .flatten() else {
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host.addr(), FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG, resources));
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_render_texture_pool",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates an empty GL render texture pool lent through the host as a handle; it binds to the host's GL context when first used. Returns NULL for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_texture_pool|flight_sdk::GlRenderTexturePool"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_render_texture_pool(host: *mut FfiGlContextHandle) -> *mut flight_sdk::GlRenderTexturePool {
    if ffi_with_ready_sdl_gl_host(host, |_| return ()).is_none() {
        return std::ptr::null_mut();
    }
    let pool = flight_sdk::create_gl_render_texture_pool();
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host.addr(), FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG, pool));
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_render_pass",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases a pass from flight_begin_gl_render_pass through its host. An open pass is ended first, exactly once, through the same end flight_end_gl_render_pass runs; a pass whose end GL refuses stays open and is not freed. NULL and refused handles are ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|ptr"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_render_pass(ptr: *mut flight_sdk::GlRenderPass) {
    ffi_release_sdl_gl_object(ptr.addr(), FFI_SDL_GL_RENDER_PASS_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_render_texture_pool",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases a pool from flight_create_gl_render_texture_pool through its host. NULL and refused handles are ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|ptr"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_render_texture_pool(ptr: *mut flight_sdk::GlRenderTexturePool) {
    ffi_release_sdl_gl_object(ptr.addr(), FFI_SDL_GL_RENDER_TEXTURE_POOL_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_render_view_resources",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases a render view from flight_create_gl_render_view_resources through its host. NULL and refused handles are ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|ptr"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_render_view_resources(ptr: *mut flight_sdk::GlRenderViewResources) {
    ffi_release_sdl_gl_object(ptr.addr(), FFI_SDL_GL_RENDER_VIEW_RESOURCES_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_screen_render_target",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases a screen render target from flight_create_gl_screen_render_target through its host. NULL and refused handles are ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|ptr"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_screen_render_target(ptr: *mut flight_sdk::GlScreenRenderTarget) {
    ffi_release_sdl_gl_object(ptr.addr(), FFI_SDL_GL_SCREEN_RENDER_TARGET_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_create_gl_scene_2d_render_proxies",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates the empty scene 2D render proxies a GL render state prepares and renders through, lent through the host as a handle. Returns NULL for a refused host. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_scene_2d_render_proxies|flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_scene_2d_render_proxies(host: *mut FfiGlContextHandle) -> *mut std::ffi::c_void {
    if ffi_with_ready_sdl_gl_host(host, |_| return ()).is_none() {
        return std::ptr::null_mut();
    }
    let proxies = flight_sdk::RenderProxies2D::<flight_sdk::GlRenderState>::default();
    return std::ptr::without_provenance_mut(ffi_lend_sdl_gl_object(host.addr(), FFI_SDL_GL_SCENE_2D_RENDER_PROXIES_TOKEN_TAG, proxies));
}"#,
    },
    HostWrapper {
        name: "flight_free_gl_scene_2d_render_proxies",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases proxies from flight_create_gl_scene_2d_render_proxies. NULL and refused handles are ignored. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|proxies"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_scene_2d_render_proxies(proxies: *mut flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>) {
    ffi_release_sdl_gl_object(proxies.addr(), FFI_SDL_GL_SCENE_2D_RENDER_PROXIES_TOKEN_TAG);
}"#,
    },
    HostWrapper {
        name: "flight_prepare_gl_scene_2d_render",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Propagates transforms, alpha, visibility and blend modes from source into the proxies a GL render state renders, and creates renderer data for newly seen nodes. Returns false for a refused state or proxies, or a NULL source. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_prepare_gl_scene_2d_render(state: *mut flight_sdk::GlRenderState, proxies: *mut flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>, source: *const FlightNode) -> bool {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(proxies) = ffi_resolve_sdl_gl_scene_2d_render_proxies(proxies.cast()) else {
        return false;
    };
    let Some(ffi_node_source) = (unsafe { ffi_node_handle(source) }) else {
        return false;
    };
    let node_source = ffi_node_source.node.clone();
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::prepare_scene_2d_render::<flight_sdk::GlRenderState>(unsafe { &mut *state }, unsafe { &mut *proxies }, &node_source))).unwrap_or(false);
}"#,
    },
    HostWrapper {
        name: "flight_begin_gl_render_pass",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Begins a render pass of state into target, a screen or texture render target handle, clearing it with clear when clear is not NULL. Returns the open pass as a handle, or NULL for a refused state or target, when the state already has a pass open, or when GL refuses the target. End it with flight_end_gl_render_pass before beginning another on the same state; freeing an open pass ends it. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_render_pass|flight_sdk::GlRenderPass"]
#[doc = "flight-ffi nullable|clear"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_gl_render_pass(state: *mut flight_sdk::GlRenderState, target: *mut std::ffi::c_void, clear: *const flight_sdk::RenderTargetClear) -> *mut flight_sdk::GlRenderPass {
    let state_token = state.addr();
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return std::ptr::null_mut();
    };
    let Some(target) = ffi_resolve_sdl_gl_any_render_target(target) else {
        return std::ptr::null_mut();
    };
    if ffi_has_sdl_gl_open_pass(state_token) {
        return std::ptr::null_mut();
    }
    let Some(host) = ffi_get_sdl_gl_object_host(state_token) else {
        return std::ptr::null_mut();
    };
    let clear = unsafe { clear.as_ref() };
    let Ok(Ok(pass)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::begin_gl_render_pass(unsafe { &*state }, unsafe { &*target }, clear, None))) else {
        return std::ptr::null_mut();
    };
    let pass_token = ffi_lend_sdl_gl_object(host, FFI_SDL_GL_RENDER_PASS_TOKEN_TAG, pass);
    if pass_token == 0 {
        return std::ptr::null_mut();
    }
    let _ = ffi_with_sdl_gl_object_entry(pass_token, |entry| {
        entry.pass_state = state_token;
    });
    let _ = ffi_with_sdl_gl_object_entry(state_token, |entry| {
        entry.open_pass = pass_token;
    });
    return std::ptr::without_provenance_mut(pass_token);
}"#,
    },
    HostWrapper {
        name: "flight_get_gl_current_render_pass",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Returns the open pass of state, borrowed: the same handle flight_begin_gl_render_pass returned for it, never a second one. NULL when the state has no pass open or is refused. Do not free it through this call; it is freed, or ends, as that handle. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi ownership|borrowed|the pass is ended and freed"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_current_render_pass(state: *const flight_sdk::GlRenderState) -> *mut flight_sdk::GlRenderPass {
    let state_token = state.addr();
    if ffi_resolve_sdl_gl_render_state(state).is_none() {
        return std::ptr::null_mut();
    }
    let pass = ffi_with_sdl_gl_object_entry(state_token, |entry| entry.open_pass).unwrap_or(0);
    if pass == 0 || !ffi_is_sdl_gl_pass_open_on(state_token, pass) {
        return std::ptr::null_mut();
    }
    return std::ptr::without_provenance_mut(pass);
}"#,
    },
    HostWrapper {
        name: "flight_end_gl_render_pass",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Ends pass, the open pass of state, restoring the GL state it saved; the pass stops being the state's open pass only once the end succeeds. Returns false for a refused state or pass, a pass that is not the state's open pass, an already ended pass, or an end GL refused, which leaves the pass open. The pass handle stays valid until freed. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_gl_render_pass(state: *mut flight_sdk::GlRenderState, pass: *mut flight_sdk::GlRenderPass) -> bool {
    let (state_token, pass_token) = (state.addr(), pass.addr());
    if ffi_resolve_sdl_gl_render_state(state).is_none() || ffi_resolve_sdl_gl_render_pass(pass).is_none() {
        return false;
    }
    if !ffi_is_sdl_gl_pass_open_on(state_token, pass_token) {
        return false;
    }
    let is_render = ffi_with_sdl_gl_object_entry(pass_token, |entry| entry.pass_kind)
        == Some(FfiSdlGlPassKind::Render);
    if !is_render {
        return false;
    }
    return ffi_end_sdl_gl_open_pass(state_token);
}"#,
    },
    HostWrapper {
        name: "flight_clear_gl_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Clears target, a screen or texture render target handle, to clear. Returns false for a refused target or a NULL clear. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clear_gl_render_target(target: *mut std::ffi::c_void, clear: *const flight_sdk::RenderTargetClear) -> bool {
    let Some(target) = ffi_resolve_sdl_gl_any_render_target(target) else {
        return false;
    };
    let Some(clear) = (unsafe { clear.as_ref() }) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::clear_gl_render_target(unsafe { &*target }, clear))).is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_clear_gl_render_target_attachments",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Clears target's attachments, including depth and stencil, to clear. Returns false for a refused target or a NULL clear. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clear_gl_render_target_attachments(target: *mut std::ffi::c_void, clear: *const flight_sdk::RenderTargetClear) -> bool {
    let Some(target) = ffi_resolve_sdl_gl_any_render_target(target) else {
        return false;
    };
    let Some(clear) = (unsafe { clear.as_ref() }) else {
        return false;
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::clear_gl_render_target_attachments(unsafe { &*target }, clear))).is_ok();
}"#,
    },
    HostWrapper {
        name: "flight_present_gl_render_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Draws the texture render target target into destination, a screen or texture render target handle, or into the bound framebuffer when destination is NULL, converting linear color to sRGB. Returns false for a refused state, target or destination, or when GL fails. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[doc = "flight-ffi nullable|destination"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_present_gl_render_target(state: *mut flight_sdk::GlRenderState, target: *mut flight_sdk::GlTextureRenderTarget, destination: *mut std::ffi::c_void) -> bool {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(target) = ffi_resolve_sdl_gl_texture_render_target(target) else {
        return false;
    };
    let destination = if destination.is_null() {
        None
    } else {
        let Some(destination) = ffi_resolve_sdl_gl_any_render_target(destination) else {
            return false;
        };
        Some(destination)
    };
    return matches!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::present_gl_render_target(unsafe { &mut *state }, unsafe { &*target }, destination.map(|destination| return unsafe { &*destination })))), Ok(Ok(())));
}"#,
    },
    HostWrapper {
        name: "flight_read_gl_render_target_pixels",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Reads the width by height rectangle at x, y of the texture render target target into out as tightly packed RGBA8 rows, out_len bytes long. Returns false for a refused state or target, a NULL out, an out_len short of width * height * 4, or when GL fails. SDL GL host calls must come from the thread that created the host, with its GL context current there (flight_make_sdl_host_gl_context_current); on any other thread every handle is refused. A Rust panic is contained and returns the failure value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_gl_render_target_pixels(state: *mut flight_sdk::GlRenderState, target: *mut flight_sdk::GlTextureRenderTarget, x: i32, y: i32, width: i32, height: i32, out: *mut u8, out_len: usize) -> bool {
    let Some(state) = ffi_resolve_sdl_gl_render_state(state) else {
        return false;
    };
    let Some(target) = ffi_resolve_sdl_gl_texture_render_target(target) else {
        return false;
    };
    let (Ok(rows), Ok(columns)) = (usize::try_from(height), usize::try_from(width)) else {
        return false;
    };
    let Some(needed) = rows.checked_mul(columns).and_then(|pixels| return pixels.checked_mul(4)) else {
        return false;
    };
    if out.is_null() || out_len < needed {
        return false;
    }
    let output = unsafe { std::slice::from_raw_parts_mut(out, needed) };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return flight_sdk::read_gl_render_target_pixels(unsafe { &*state }, unsafe { &*target }, x, y, width, height, flight_sdk::GlReadbackBuffer::U8(output)))).unwrap_or(false);
}"#,
    },
];
