//! The add-on seam: what a Rust crate compiled into the same library as Flight needs to turn the
//! handles C passes it back into Rust values, and Rust values into handles.
//!
//! An add-on depends on this crate, writes its own `extern "C"` functions, and builds one library
//! that exports Flight's functions and its own. It is tied to the exact Flight version it was built
//! with.
//!
//! Every function that takes a handle returns `None` for NULL. A token handle (every handle here
//! except `FlightNode` and `WgpuRenderState`) that is stale, forged, of another family or, for a
//! creator-thread handle, used from another thread, also returns `None`. `FlightNode` and
//! `WgpuRenderState` handles are real pointers, so the caller must pass a live one.
//!
//! A `with_*` function lends its value for one closure call. A panic in the closure is contained
//! and returns `None`; what the closure had already changed stays changed. The closure must not
//! call back into the C surface with the same handle.

use flight_sdk::render_wgpu::contract::WgpuRenderPass;
use flight_sdk::{Node, Node2DRef, NodeRef, Ref, WgpuRenderState};

#[cfg(any(feature = "host-sdl", feature = "host-winit"))]
use crate::FfiNativeWindowHandle;
#[cfg(feature = "host-sdl")]
use crate::FfiSdlGlHostHandle;
#[cfg(feature = "host-sdl-services")]
use crate::FfiSdlServiceHostHandle;
#[cfg(feature = "host-text")]
use crate::FfiTextHostHandle;
#[cfg(feature = "host-winit")]
use crate::FfiWinitHostHandle;
use crate::{
    FfiWgpuRenderPassHandle, FfiWgpuRenderPassKind, FfiWgpuRenderPassPhase,
    FfiWgpuRenderPassRelation, FlightNode,
};

/// Creates an owned handle holding one shared reference to `node`. The receiver releases it with
/// `flight_free_node`; the node itself lives while its graph or any handle retains it. Any thread.
pub fn create_flight_node_handle(node: NodeRef) -> *mut FlightNode {
    return Box::into_raw(Box::new(crate::ffi_node_from_node_ref(node)));
}

/// The node a handle holds, as a new shared reference that outlives the handle.
///
/// # Safety
///
/// `handle` is NULL or a live `FlightNode` that no other thread frees during the call.
pub unsafe fn get_flight_node_handle_node(handle: *const FlightNode) -> Option<NodeRef> {
    return Some(unsafe { crate::ffi_node_handle(handle) }?.node.clone());
}

/// The 2D node a handle holds, as a new shared reference; `None` when it holds another family.
///
/// # Safety
///
/// `handle` is NULL or a live `FlightNode` that no other thread frees during the call.
pub unsafe fn get_flight_node_handle_node2d(handle: *const FlightNode) -> Option<Node2DRef> {
    return unsafe { crate::ffi_node_handle(handle) }?.node2d.clone();
}

/// The node a handle holds as its concrete type, such as `Shape`, as a new shared reference;
/// `None` when the node is another type.
///
/// # Safety
///
/// `handle` is NULL or a live `FlightNode` that no other thread frees during the call.
pub unsafe fn get_flight_node_handle_node_of_type<T: Node + 'static>(
    handle: *const FlightNode,
) -> Option<Ref<T>> {
    return crate::ffi_node_concrete::<T>(unsafe { crate::ffi_node_handle(handle) }?);
}

/// Lends the GL render state a handle names. `None` when its context is not current on this thread
/// or a callback-scoped pass is open. Creator thread only.
///
/// # Safety
///
/// No other reference to the state is live, and the closure calls no C function that takes this
/// state or anything created from it: such a call would alias the lent reference.
#[cfg(feature = "gl")]
pub unsafe fn with_gl_render_state_handle<R>(
    handle: *const flight_sdk::GlRenderState,
    call: impl FnOnce(&mut flight_sdk::GlRenderState) -> R,
) -> Option<R> {
    let state = crate::ffi_resolve_sdl_gl_render_state(handle)?;
    return contain_addon_panic(|| call(unsafe { &mut *state }));
}

/// Lends the 2D render proxies a GL handle names. Creator thread only, with the context current.
///
/// # Safety
///
/// No other reference to the proxies is live, and the closure calls no C function that takes them.
#[cfg(feature = "gl")]
pub unsafe fn with_gl_scene_2d_render_proxies_handle<R>(
    handle: *const std::ffi::c_void,
    call: impl FnOnce(&mut flight_sdk::RenderProxies2D<flight_sdk::GlRenderState>) -> R,
) -> Option<R> {
    let proxies = crate::ffi_resolve_sdl_gl_scene_2d_render_proxies(handle)?;
    return contain_addon_panic(|| call(unsafe { &mut *proxies }));
}

/// Lends the SDL host behind a host handle. `None` while another call holds the host. Creator
/// thread only.
#[cfg(feature = "host-sdl")]
pub fn with_sdl_host_handle<R>(
    handle: *const FfiSdlGlHostHandle,
    call: impl FnOnce(&mut flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    let window = match crate::ffi_find_sdl_wgpu_compat(handle.addr()) {
        Some(owner) => owner.window.get(),
        None => crate::ffi_sdl_gl_compat_window(crate::ffi_resolve_sdl_gl_host(handle)?)?,
    };
    return with_sdl_native_window_handle(window, call);
}

/// Lends the SDL host behind a native window handle; `None` for a window of another backend or
/// while another call holds the host. Creator thread only.
#[cfg(feature = "host-sdl")]
pub fn with_sdl_native_window_handle<R>(
    handle: *const FfiNativeWindowHandle,
    call: impl FnOnce(&mut flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    return contain_addon_panic(|| crate::ffi_with_sdl_native_window_host_mut(handle, call))
        .flatten();
}

/// Lends the SDL service host a handle names, for its audio, dialog, clipboard, gamepad and power
/// capabilities. `None` while another call holds the host. Creator thread only.
#[cfg(feature = "host-sdl-services")]
pub fn with_sdl_service_host_handle<R>(
    handle: *const FfiSdlServiceHostHandle,
    call: impl FnOnce(&mut flight_host_sdl::SdlServiceHost) -> R,
) -> Option<R> {
    let entry = crate::ffi_find_sdl_service_host(handle.addr())?;
    let mut host = entry.host.try_borrow_mut().ok()?;
    let host = host.as_mut()?;
    return contain_addon_panic(|| call(host));
}

/// Lends the text host a handle names. Any thread; one lock serializes every text host call, so the
/// closure must call no C function that takes a text host, shaper or font loader: it would
/// deadlock.
#[cfg(feature = "host-text")]
pub fn with_text_host_handle<R>(
    handle: *mut FfiTextHostHandle,
    call: impl FnOnce(&flight_host_text::TextHost) -> R,
) -> Option<R> {
    return crate::ffi_with_text_host(handle, |entry| call(&entry.host));
}

/// Lends the open WGPU render pass a handle names and keeps its state claimed for the call, so any
/// other C call on that state is refused meanwhile. `None` when the pass has ended, is not the
/// innermost pass, or its state is in use.
///
/// # Safety
///
/// The render state the pass was opened on is live and not moved, and no Rust reference to it is
/// live elsewhere. The closure does not end the pass.
pub unsafe fn with_wgpu_render_pass_handle<R>(
    handle: *mut FfiWgpuRenderPassHandle,
    call: impl FnOnce(&mut WgpuRenderPass<'_>) -> R,
) -> Option<R> {
    let mut held = crate::ffi_start_wgpu_render_pass_call(handle)?;
    match unsafe { crate::ffi_classify_wgpu_render_pass(&held.entry) } {
        FfiWgpuRenderPassRelation::ExactTop => {}
        FfiWgpuRenderPassRelation::ExactBelowTop => return None,
        FfiWgpuRenderPassRelation::Stale => {
            held.settle = FfiWgpuRenderPassPhase::Stale;
            return None;
        }
    }
    let entry = held.entry;
    return contain_addon_panic(|| {
        if entry.kind == FfiWgpuRenderPassKind::Scoped {
            let pass = std::ptr::with_exposed_provenance_mut::<WgpuRenderPass<'_>>(entry.context);
            return call(unsafe { &mut *pass });
        }
        let state = std::ptr::with_exposed_provenance_mut::<WgpuRenderState>(entry.state);
        return call(&mut WgpuRenderPass {
            state: unsafe { &mut *state },
            index: entry.index,
        });
    });
}

/// Lends a WGPU render state and keeps it claimed for the call, so any other C call on it is
/// refused meanwhile. `None` while another call holds the state or a pass is open on it.
///
/// # Safety
///
/// `handle` is NULL or a live `WgpuRenderState` that no Rust reference elsewhere borrows.
pub unsafe fn with_wgpu_render_state_handle<R>(
    handle: *mut WgpuRenderState,
    call: impl FnOnce(&mut WgpuRenderState) -> R,
) -> Option<R> {
    let _claim = crate::ffi_claim_wgpu_render_state(handle, true)?;
    return contain_addon_panic(|| call(unsafe { &mut *handle }));
}

/// Lends the Winit host behind a host handle. `None` while another call holds the host. Creator
/// thread only.
#[cfg(feature = "host-winit")]
pub fn with_winit_host_handle<R>(
    handle: *const FfiWinitHostHandle,
    call: impl FnOnce(&mut flight_host_winit::WinitHost) -> R,
) -> Option<R> {
    return with_winit_native_window_handle(
        crate::ffi_find_winit_host(handle.addr())?.window.get(),
        call,
    );
}

/// Lends the Winit host behind a native window handle; `None` for a window of another backend or
/// while another call holds the host. Creator thread only.
#[cfg(feature = "host-winit")]
pub fn with_winit_native_window_handle<R>(
    handle: *const FfiNativeWindowHandle,
    call: impl FnOnce(&mut flight_host_winit::WinitHost) -> R,
) -> Option<R> {
    let window = unsafe { crate::ffi_native_window_pointer(handle)?.as_ref() }?;
    let mut host = flight_host_native_loop::borrow_winit_native_window_mut(&window.window)?;
    return contain_addon_panic(|| call(&mut host));
}

fn contain_addon_panic<R>(call: impl FnOnce() -> R) -> Option<R> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).ok();
}
