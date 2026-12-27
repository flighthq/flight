#![doc = include_str!("../README.md")]

mod input_translation;
mod native_cursor;
#[cfg(feature = "gamepad")]
mod native_gamepad;
mod native_locale;
mod native_power;
#[cfg(any(
    feature = "audio",
    feature = "clipboard",
    feature = "dialogs",
    feature = "filesystem",
    feature = "gamepad",
    feature = "power",
    feature = "preferences",
    feature = "timers"
))]
mod native_services;
mod sdl_host;
mod sdl_host_gl_context;
#[cfg(feature = "dialogs")]
mod service_dialogs;
#[cfg(all(unix, any(feature = "filesystem", feature = "preferences")))]
mod service_storage;

pub use input_translation::*;
#[cfg(any(
    feature = "audio",
    feature = "clipboard",
    feature = "dialogs",
    feature = "filesystem",
    feature = "gamepad",
    feature = "power",
    feature = "preferences",
    feature = "timers"
))]
pub use native_services::*;

pub mod contract;

pub use contract::SdlEventLoop;
pub use contract::SdlGlShareSource;
pub use contract::SdlHost;
pub use contract::SdlHostFailure;
pub use contract::SdlHostFailureKind;
pub use contract::SdlHostGlContext;
pub use contract::SdlHostOptions;
pub use contract::SdlHostRenderBackend;
pub use contract::SdlPumpStatus;
pub use contract::create_default_sdl_host_options;
pub use contract::create_sdl_event_loop;
pub use contract::create_sdl_event_loop_host;
pub use contract::create_sdl_gl_window_options;
pub use contract::create_sdl_host;
pub use contract::create_sdl_host_gl_context;
pub use contract::create_sdl_host_options;
pub use contract::create_sdl_host_surface;
pub use contract::destroy_sdl_event_loop;
pub use contract::destroy_sdl_host;
pub use contract::destroy_sdl_host_gl_context;
pub use contract::explain_sdl_host_failure;
pub use contract::explain_sdl_host_gl_reset_detection;
pub use contract::explain_sdl_pump_status;
pub use contract::force_sdl_host_gl_context_loss;
pub use contract::get_sdl_host_app_locale_capability;
pub use contract::get_sdl_host_app_loop_capability;
pub use contract::get_sdl_host_app_path_capability;
pub use contract::get_sdl_host_canvas_capabilities;
pub use contract::get_sdl_host_canvas_capability;
pub use contract::get_sdl_host_cursor_backend;
pub use contract::get_sdl_host_display_handle;
pub use contract::get_sdl_host_element_fullscreen_capability;
pub use contract::get_sdl_host_fullscreen_target;
pub use contract::get_sdl_host_gamepad_rumble_capability;
pub use contract::get_sdl_host_gl_capabilities;
pub use contract::get_sdl_host_gl_capability;
pub use contract::get_sdl_host_gl_context_owner;
pub use contract::get_sdl_host_input_cursor_position_capability;
pub use contract::get_sdl_host_input_drop_file_capability;
pub use contract::get_sdl_host_input_focus_capability;
pub use contract::get_sdl_host_input_ingress_capability;
pub use contract::get_sdl_host_input_pointer_lock_capability;
pub use contract::get_sdl_host_input_source;
pub use contract::get_sdl_host_input_text_input_capability;
pub use contract::get_sdl_host_lifecycle_capability;
pub use contract::get_sdl_host_native_window;
pub use contract::get_sdl_host_pointer_lock_target;
pub use contract::get_sdl_host_power_capabilities;
pub use contract::get_sdl_host_power_keep_awake_capability;
pub use contract::get_sdl_host_render_target;
pub use contract::get_sdl_host_screen_capabilities;
pub use contract::get_sdl_host_screen_display_mode_capability;
pub use contract::get_sdl_host_screen_query_capability;
pub use contract::get_sdl_host_shell_external_capability;
pub use contract::get_sdl_host_surface_capabilities;
pub use contract::get_sdl_host_surface_display_capability;
pub use contract::get_sdl_host_surface_resize_capability;
pub use contract::get_sdl_host_wgpu_capabilities;
pub use contract::get_sdl_host_wgpu_capability;
pub use contract::get_sdl_host_wgpu_device;
pub use contract::get_sdl_host_wgpu_format;
pub use contract::get_sdl_host_window_appearance_capability;
pub use contract::get_sdl_host_window_attach_capability;
pub use contract::get_sdl_host_window_attention_capability;
pub use contract::get_sdl_host_window_capabilities;
pub use contract::get_sdl_host_window_focus_capability;
pub use contract::get_sdl_host_window_fullscreen_capability;
pub use contract::get_sdl_host_window_geometry_capability;
pub use contract::get_sdl_host_window_handle;
pub use contract::get_sdl_host_window_lifecycle_capability;
pub use contract::get_sdl_host_window_resize_target;
pub use contract::get_sdl_host_window_size_constraints_capability;
pub use contract::get_sdl_host_window_state_capability;
pub use contract::get_sdl_host_window_visibility_capability;
pub use contract::get_sdl_host_window_z_order_capability;
pub use contract::get_sdl_preferred_locale;
pub use contract::get_sdl_user_folder;
pub use contract::is_sdl_host_gl_context_current;
pub use contract::is_sdl_host_transparent;
pub use contract::is_sdl_host_wgpu_frame_open;
pub use contract::make_sdl_host_gl_context_current;
pub use contract::present_sdl_host_gl;
pub use contract::pump_sdl_host;
pub use contract::pump_sdl_host_timeout;
pub use contract::request_sdl_host_exit;
pub use contract::restore_sdl_host_gl_context;
pub use contract::run_sdl_host;
pub use contract::run_sdl_host_with_access;
pub use flight_host_platform_native::desktop;
