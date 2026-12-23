#![doc = include_str!("../README.md")]

mod input_translation;
mod native_cursor;
mod native_locale;
mod native_power;

pub use input_translation::*;

// The host implementation is added beside the independently testable translation seam.
mod winit_host;

pub mod contract;

pub use contract::WinitEventLoop;
pub use contract::WinitHost;
pub use contract::WinitHostFailure;
pub use contract::WinitHostFailureKind;
pub use contract::WinitHostOptions;
pub use contract::WinitHostPowerPreference;
pub use contract::WinitHostRenderBackend;
pub use contract::WinitPumpStatus;
pub use contract::create_winit_event_loop;
pub use contract::create_winit_event_loop_host;
pub use contract::create_winit_host;
pub use contract::create_winit_host_options;
pub use contract::create_winit_host_surface;
pub use contract::create_winit_window_options;
pub use contract::destroy_winit_event_loop;
pub use contract::destroy_winit_host;
pub use contract::enable_winit_host_presented_frame_capture;
pub use contract::enable_winit_host_screen_copy;
pub use contract::explain_winit_host_failure;
pub use contract::explain_winit_pump_status;
pub use contract::get_winit_host_adapter_backend;
pub use contract::get_winit_host_adapter_name;
pub use contract::get_winit_host_app_locale_capability;
pub use contract::get_winit_host_app_loop_capability;
pub use contract::get_winit_host_app_path_capability;
pub use contract::get_winit_host_cursor_backend;
pub use contract::get_winit_host_display_handle;
pub use contract::get_winit_host_element_fullscreen_capability;
pub use contract::get_winit_host_fullscreen_target;
pub use contract::get_winit_host_input_capabilities;
pub use contract::get_winit_host_input_cursor_position_capability;
pub use contract::get_winit_host_input_drop_file_capability;
pub use contract::get_winit_host_input_focus_capability;
pub use contract::get_winit_host_input_ingress_capability;
pub use contract::get_winit_host_input_pointer_lock_capability;
pub use contract::get_winit_host_input_source;
pub use contract::get_winit_host_input_target;
pub use contract::get_winit_host_input_text_input_capability;
pub use contract::get_winit_host_lifecycle_capability;
pub use contract::get_winit_host_message_dialog;
pub use contract::get_winit_host_native_window;
pub use contract::get_winit_host_power_capabilities;
pub use contract::get_winit_host_render_target;
pub use contract::get_winit_host_screen_capabilities;
pub use contract::get_winit_host_screen_display_mode_capability;
pub use contract::get_winit_host_screen_query_capability;
pub use contract::get_winit_host_shell_external_capability;
pub use contract::get_winit_host_surface_alpha_mode;
pub use contract::get_winit_host_surface_capabilities;
pub use contract::get_winit_host_surface_display_capability;
pub use contract::get_winit_host_surface_resize_capability;
pub use contract::get_winit_host_wgpu_capability;
pub use contract::get_winit_host_wgpu_device;
pub use contract::get_winit_host_window_appearance_capability;
pub use contract::get_winit_host_window_attention_capability;
pub use contract::get_winit_host_window_capabilities;
pub use contract::get_winit_host_window_focus_capability;
pub use contract::get_winit_host_window_fullscreen_capability;
pub use contract::get_winit_host_window_geometry_capability;
pub use contract::get_winit_host_window_handle;
pub use contract::get_winit_host_window_lifecycle_capability;
pub use contract::get_winit_host_window_size_constraints_capability;
pub use contract::get_winit_host_window_state_capability;
pub use contract::get_winit_host_window_visibility_capability;
pub use contract::get_winit_host_window_z_order_capability;
pub use contract::is_winit_host_software_adapter;
pub use contract::pump_winit_host;
pub use contract::pump_winit_host_timeout;
pub use contract::read_winit_host_presented_frame;
pub use contract::request_winit_host_exit;
pub use contract::run_winit_host;

pub use contract::get_winit_preferred_locale;
pub use contract::is_winit_host_transparent;
pub use flight_host_platform_native::desktop;
#[cfg(target_os = "android")]
pub use winit_host::android;
