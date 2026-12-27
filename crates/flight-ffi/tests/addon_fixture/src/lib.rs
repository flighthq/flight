//! An add-on's own C functions, written against `flight_ffi::addon` only.

use flight_ffi::FlightNode;
use flight_ffi::addon::{
    create_flight_node_handle, get_flight_node_handle_node, get_flight_node_handle_node_of_type,
    get_flight_node_handle_node2d, with_wgpu_render_pass_handle, with_wgpu_render_state_handle,
};
use flight_sdk::Shape;

/// The node's alpha, or -1 for NULL and nodes without one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addon_fixture_get_node2d_alpha(node: *const FlightNode) -> f32 {
    let Some(node) = (unsafe { get_flight_node_handle_node2d(node) }) else {
        return -1.0;
    };
    return node.read().unwrap().node2d_fields().alpha;
}

/// A second owned handle to the same node, released with `flight_free_node`; NULL for NULL.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addon_fixture_clone_node(node: *const FlightNode) -> *mut FlightNode {
    return unsafe { get_flight_node_handle_node(node) }
        .map_or(std::ptr::null_mut(), create_flight_node_handle);
}

/// Whether the node is a `Shape`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addon_fixture_is_shape(node: *const FlightNode) -> bool {
    return unsafe { get_flight_node_handle_node_of_type::<Shape>(node) }.is_some();
}

/// How many seam functions that lend a value refuse NULL without running their closure. Naming
/// each one also proves its signature is usable from an outside crate.
#[unsafe(no_mangle)]
pub extern "C" fn addon_fixture_count_null_refusals() -> u32 {
    let mut refused = 0;
    refused +=
        u32::from(unsafe { with_wgpu_render_pass_handle(std::ptr::null_mut(), |_| ()) }.is_none());
    refused +=
        u32::from(unsafe { with_wgpu_render_state_handle(std::ptr::null_mut(), |_| ()) }.is_none());
    #[cfg(feature = "native")]
    {
        refused += count_native_null_refusals();
    }
    return refused;
}

#[cfg(feature = "native")]
fn count_native_null_refusals() -> u32 {
    use flight_ffi::addon::*;
    use std::ptr::{null, null_mut};
    return [
        unsafe { with_gl_render_state_handle(null(), |_| ()) },
        unsafe { with_gl_scene_2d_render_proxies_handle(null(), |_| ()) },
        with_sdl_host_handle(null(), |_: &mut flight_host_sdl::SdlHost| ()),
        with_sdl_native_window_handle(null(), |_: &mut flight_host_sdl::SdlHost| ()),
        with_sdl_service_host_handle(null(), |_: &mut flight_host_sdl::SdlServiceHost| ()),
        with_text_host_handle(null_mut(), |_: &flight_host_text::TextHost| ()),
        with_winit_host_handle(null(), |_: &mut flight_host_winit::WinitHost| ()),
        with_winit_native_window_handle(null(), |_: &mut flight_host_winit::WinitHost| ()),
    ]
    .iter()
    .filter(|result| result.is_none())
    .count() as u32;
}

/// Live handles from the stock C functions, one per lending function.
#[cfg(feature = "native")]
#[repr(C)]
pub struct AddonFixtureHandles {
    gl_state: *const flight_sdk::GlRenderState,
    gl_proxies: *const std::ffi::c_void,
    sdl_host: *const flight_ffi::FfiSdlGlHostHandle,
    sdl_window: *const flight_ffi::FfiNativeWindowHandle,
    sdl_services: *const flight_ffi::FfiSdlServiceHostHandle,
    text_host: *mut flight_ffi::FfiTextHostHandle,
    winit_host: *const flight_ffi::FfiWinitHostHandle,
    winit_window: *const flight_ffi::FfiNativeWindowHandle,
    wgpu_state: *mut flight_sdk::WgpuRenderState,
    wgpu_pass: *mut flight_ffi::FfiWgpuRenderPassHandle,
}

/// One bit per handle, in field order, whose value was lent and read. The WGPU state bit stays
/// clear while its pass is open.
#[cfg(feature = "native")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addon_fixture_read_native_handles(
    handles: *const AddonFixtureHandles,
) -> u32 {
    use flight_ffi::addon::*;
    use flight_host_text::get_text_host_shaper_capabilities;
    use flight_host_winit::get_winit_host_input_source;
    let handles = unsafe { &*handles };
    let lent = [
        unsafe {
            with_gl_render_state_handle(handles.gl_state, |state| state.render.pixel_ratio > 0.0)
        },
        unsafe { with_gl_scene_2d_render_proxies_handle(handles.gl_proxies, |_| true) },
        with_sdl_host_handle(handles.sdl_host, |host| {
            flight_host_sdl::make_sdl_host_gl_context_current(host).is_ok()
        }),
        with_sdl_native_window_handle(handles.sdl_window, |host| {
            flight_host_sdl::make_sdl_host_gl_context_current(host).is_ok()
        }),
        with_sdl_service_host_handle(handles.sdl_services, |_| true),
        with_text_host_handle(handles.text_host, |host| {
            get_text_host_shaper_capabilities(host).shaper.is_some()
        }),
        with_winit_host_handle(handles.winit_host, |host| {
            let _source = get_winit_host_input_source(host);
            return true;
        }),
        with_winit_native_window_handle(handles.winit_window, |host| {
            let _source = get_winit_host_input_source(host);
            return true;
        }),
        unsafe { with_wgpu_render_state_handle(handles.wgpu_state, |_| true) },
        unsafe { with_wgpu_render_pass_handle(handles.wgpu_pass, |pass| pass.index == 0) },
    ];
    return lent
        .iter()
        .enumerate()
        .filter(|(_, lent)| **lent == Some(true))
        .fold(0, |bits, (index, _)| bits | 1 << index);
}

/// Whether a lent WGPU state is refused to a second borrower, a panic in the closure is contained,
/// and the state is free again after both.
#[cfg(feature = "native")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn addon_fixture_holds_wgpu_state_claim(
    state: *mut flight_sdk::WgpuRenderState,
) -> bool {
    let nested = unsafe {
        with_wgpu_render_state_handle(state, |_| with_wgpu_render_state_handle(state, |_| ()))
    };
    let panicked = unsafe {
        with_wgpu_render_state_handle(state, |_| -> () { panic!("contained by the seam") })
    };
    let after = unsafe { with_wgpu_render_state_handle(state, |_| ()) };
    return nested == Some(None) && panicked.is_none() && after.is_some();
}
