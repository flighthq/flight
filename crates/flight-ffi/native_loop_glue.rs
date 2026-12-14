// Common, directly owned native loop/window state. Backend constructors live in their own guarded
// sections; this file contains no process-global or thread-local owner registry.
pub struct FfiNativeEventLoopHandle {
    _private: [u8; 0],
}

pub struct FfiNativeWindowOpaque {
    _private: [u8; 0],
}

pub type FfiNativeWindowHandle = FfiNativeWindowOpaque;

const FFI_NATIVE_EVENT_LOOP_MAGIC: u64 = 0x464C_4E4C_4F4F_5031;
const FFI_NATIVE_WINDOW_MAGIC: u64 = 0x464C_4E57_494E_3031;
const FFI_NATIVE_CARRIER_MAGIC: u64 = 0x464C_4E43_4152_3031;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FfiNativeBackendKind {
    #[cfg(feature = "host-sdl")]
    Sdl,
    #[cfg(feature = "host-winit")]
    Winit,
}

enum FfiNativeWindowBackend {
    #[cfg(feature = "host-sdl")]
    Sdl(std::cell::RefCell<flight_host_sdl::SdlHost>),
    #[cfg(feature = "host-winit")]
    Winit(std::cell::RefCell<flight_host_winit::WinitHost>),
    #[cfg(test)]
    Test,
}

struct FfiNativeWindowSlot {
    id: u64,
    pointer: *mut FfiNativeWindowOwner,
    live: bool,
}

#[repr(C, align(256))]
struct FfiNativeEventLoopOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    backend: FfiNativeBackendKind,
    dispatch_active: std::cell::Cell<bool>,
    exit_requested: std::cell::Cell<bool>,
    next_window_id: std::cell::Cell<u64>,
    windows: std::cell::RefCell<Vec<FfiNativeWindowSlot>>,
}

#[repr(C, align(256))]
struct FfiNativeWindowCarrier {
    magic: u64,
    created_thread: std::thread::ThreadId,
    window: *mut FfiNativeWindowOwner,
    value: Box<dyn std::any::Any>,
}

#[repr(C, align(256))]
struct FfiNativeWindowOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    parent: *mut FfiNativeEventLoopOwner,
    id: u64,
    backend: std::cell::RefCell<Option<FfiNativeWindowBackend>>,
    carriers: std::cell::RefCell<Vec<Box<FfiNativeWindowCarrier>>>,
}

fn ffi_native_event_loop_pointer(
    handle: *const FfiNativeEventLoopHandle,
) -> Option<*mut FfiNativeEventLoopOwner> {
    let pointer = ffi_resolve_direct_handle::<FfiNativeEventLoopOwner>(
        handle.addr(),
        FFI_NATIVE_EVENT_LOOP_TOKEN_TAG,
    )?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic.get() != FFI_NATIVE_EVENT_LOOP_MAGIC
        || owner.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_native_window_pointer(
    handle: *const FfiNativeWindowHandle,
) -> Option<*mut FfiNativeWindowOwner> {
    let pointer = ffi_resolve_direct_handle::<FfiNativeWindowOwner>(
        handle.addr(),
        FFI_NATIVE_WINDOW_TOKEN_TAG,
    )?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic.get() != FFI_NATIVE_WINDOW_MAGIC
        || owner.created_thread != std::thread::current().id()
        || owner.backend.try_borrow().ok()?.is_none()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_create_native_event_loop(backend: FfiNativeBackendKind) -> *mut FfiNativeEventLoopHandle {
    let pointer = Box::into_raw(Box::new(FfiNativeEventLoopOwner {
        magic: std::cell::Cell::new(FFI_NATIVE_EVENT_LOOP_MAGIC),
        created_thread: std::thread::current().id(),
        backend,
        dispatch_active: std::cell::Cell::new(false),
        exit_requested: std::cell::Cell::new(false),
        next_window_id: std::cell::Cell::new(1),
        windows: std::cell::RefCell::new(Vec::new()),
    }));
    let Some(token) = ffi_tag_direct_handle(pointer, FFI_NATIVE_EVENT_LOOP_TOKEN_TAG) else {
        unsafe { drop(Box::from_raw(pointer)) };
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(token);
}

fn ffi_native_event_loop_accepts(
    event_loop: *const FfiNativeEventLoopHandle,
    backend: FfiNativeBackendKind,
) -> bool {
    return ffi_native_event_loop_pointer(event_loop)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .is_some_and(|owner| owner.backend == backend && !owner.dispatch_active.get());
}

fn ffi_create_native_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    expected_backend: FfiNativeBackendKind,
    backend: FfiNativeWindowBackend,
) -> Option<*mut FfiNativeWindowOwner> {
    let loop_pointer = ffi_native_event_loop_pointer(event_loop)?;
    let loop_owner = unsafe { loop_pointer.as_ref() }?;
    if loop_owner.backend != expected_backend || loop_owner.dispatch_active.get() {
        return None;
    }
    let id = loop_owner.next_window_id.get();
    loop_owner.next_window_id.set(id.checked_add(1)?);
    let pointer = Box::into_raw(Box::new(FfiNativeWindowOwner {
        magic: std::cell::Cell::new(FFI_NATIVE_WINDOW_MAGIC),
        created_thread: std::thread::current().id(),
        parent: loop_pointer,
        id,
        backend: std::cell::RefCell::new(Some(backend)),
        carriers: std::cell::RefCell::new(Vec::new()),
    }));
    let Ok(mut windows) = loop_owner.windows.try_borrow_mut() else {
        unsafe { drop(Box::from_raw(pointer)) };
        return None;
    };
    windows.push(FfiNativeWindowSlot {
        id,
        pointer,
        live: true,
    });
    return Some(pointer);
}

fn ffi_native_window_handle(
    pointer: *mut FfiNativeWindowOwner,
) -> Option<*mut FfiNativeWindowHandle> {
    return ffi_tag_direct_handle(pointer, FFI_NATIVE_WINDOW_TOKEN_TAG)
        .map(std::ptr::without_provenance_mut);
}

fn ffi_native_window_lend<T: 'static>(pointer: *mut FfiNativeWindowOwner, value: T) -> Option<()> {
    let owner = unsafe { pointer.as_ref() }?;
    let carrier = Box::new(FfiNativeWindowCarrier {
        magic: FFI_NATIVE_CARRIER_MAGIC,
        created_thread: std::thread::current().id(),
        window: pointer,
        value: Box::new(value),
    });
    let carrier_pointer = std::ptr::from_ref(carrier.as_ref()).cast_mut();
    ffi_tag_direct_handle(carrier_pointer, FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG)?;
    owner.carriers.try_borrow_mut().ok()?.push(carrier);
    return Some(());
}

fn ffi_get_native_window_carrier<T: 'static>(window: *const FfiNativeWindowHandle) -> *const T {
    let Some(pointer) = ffi_native_window_pointer(window) else {
        return std::ptr::null();
    };
    let Some(owner) = (unsafe { pointer.as_ref() }) else {
        return std::ptr::null();
    };
    let Ok(carriers) = owner.carriers.try_borrow() else {
        return std::ptr::null();
    };
    return carriers
        .iter()
        .find(|carrier| carrier.value.is::<T>())
        .and_then(|carrier| {
            let pointer = std::ptr::from_ref(carrier.as_ref()).cast_mut();
            return ffi_tag_direct_handle(pointer, FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG);
        })
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

fn ffi_resolve_native_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    let pointer = ffi_resolve_direct_handle::<FfiNativeWindowCarrier>(
        handle.addr(),
        FFI_NATIVE_WINDOW_CARRIER_TOKEN_TAG,
    )?;
    let carrier = unsafe { pointer.as_ref() }?;
    if carrier.magic != FFI_NATIVE_CARRIER_MAGIC
        || carrier.created_thread != std::thread::current().id()
    {
        return None;
    }
    let window = unsafe { carrier.window.as_ref() }?;
    if window.magic.get() != FFI_NATIVE_WINDOW_MAGIC
        || window.created_thread != std::thread::current().id()
        || window.backend.try_borrow().ok()?.is_none()
    {
        return None;
    }
    return carrier.value.downcast_ref::<T>().cloned();
}

fn ffi_native_window_error(message: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(message.replace('\0', " "))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

unsafe fn ffi_write_native_window_error(out_error: *mut *mut std::ffi::c_char, message: &str) {
    if !out_error.is_null() {
        unsafe { out_error.write(ffi_native_window_error(message)) };
    }
}

unsafe fn ffi_clear_native_window_error(out_error: *mut *mut std::ffi::c_char) {
    if !out_error.is_null() {
        unsafe { out_error.write(std::ptr::null_mut()) };
    }
}

struct FfiNativeDispatchClaim<'a>(&'a std::cell::Cell<bool>);

impl Drop for FfiNativeDispatchClaim<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

fn ffi_pump_native_window(pointer: *mut FfiNativeWindowOwner) -> Option<(u32, i32)> {
    let owner = unsafe { pointer.as_ref() }?;
    let mut backend = owner.backend.try_borrow_mut().ok()?;
    return match backend.as_mut()? {
        #[cfg(feature = "host-sdl")]
        FfiNativeWindowBackend::Sdl(host) => {
            let mut host = host.try_borrow_mut().ok()?;
            match flight_host_sdl::pump_sdl_host(&mut host).ok()? {
                flight_host_sdl::SdlPumpStatus::Continue => Some((0, 0)),
                flight_host_sdl::SdlPumpStatus::Exit(code) => Some((1, code)),
            }
        }
        #[cfg(feature = "host-winit")]
        FfiNativeWindowBackend::Winit(host) => {
            let mut host = host.try_borrow_mut().ok()?;
            match flight_host_winit::pump_winit_host(&mut host).ok()? {
                flight_host_winit::WinitPumpStatus::Continue => Some((0, 0)),
                flight_host_winit::WinitPumpStatus::Exit(code) => Some((1, code)),
                flight_host_winit::WinitPumpStatus::Unavailable => Some((2, 0)),
            }
        }
        #[cfg(test)]
        FfiNativeWindowBackend::Test => Some((0, 0)),
    };
}

fn ffi_destroy_native_window_backend(backend: FfiNativeWindowBackend) -> bool {
    return match backend {
        #[cfg(feature = "host-sdl")]
        FfiNativeWindowBackend::Sdl(host) => {
            flight_host_sdl::destroy_sdl_host(host.into_inner()).is_ok()
        }
        #[cfg(feature = "host-winit")]
        FfiNativeWindowBackend::Winit(host) => {
            flight_host_winit::destroy_winit_host(host.into_inner()).is_ok()
        }
        #[cfg(test)]
        FfiNativeWindowBackend::Test => true,
    };
}

fn ffi_destroy_native_window_carriers(carriers: &mut Vec<Box<FfiNativeWindowCarrier>>) {
    for carrier in carriers.drain(..).rev() {
        let value = carrier.value;
        let Ok(target) = value.downcast::<flight_sdk::WgpuRenderTarget>() else {
            continue;
        };
        if let flight_sdk::WgpuRenderTarget::Screen(screen) = *target
            && let Ok(screen) = std::sync::Arc::try_unwrap(screen)
        {
            flight_sdk::destroy_wgpu_screen_render_target(
                &mut screen
                    .into_inner()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Pumps every live window in a directly owned native event loop once on its creator thread without blocking. Native callbacks and portable input dispatch run synchronously during this call; rendering and presentation remain caller driven after it returns. Returns 0 to continue, 1 when exit was requested or a backend exits, and 2 for NULL, wrong-thread, destroyed or reentrant calls or backend failure. On 1, writes the backend exit code to optional out_exit_code."]
#[doc = "flight-ffi nullable|out_exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_native_event_loop(
    event_loop: *mut FfiNativeEventLoopHandle,
    out_exit_code: *mut i32,
) -> u32 {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_native_event_loop_pointer(event_loop) else {
            return 2;
        };
        let Some(owner) = (unsafe { pointer.as_ref() }) else {
            return 2;
        };
        if owner.dispatch_active.replace(true) {
            return 2;
        }
        let _claim = FfiNativeDispatchClaim(&owner.dispatch_active);
        if owner.exit_requested.get() {
            if !out_exit_code.is_null() {
                unsafe { out_exit_code.write(0) };
            }
            return 1;
        }
        let Ok(windows) = owner.windows.try_borrow() else {
            return 2;
        };
        for window in windows.iter().filter(|window| window.live) {
            let Some((status, code)) = ffi_pump_native_window(window.pointer) else {
                return 2;
            };
            if status == 1 {
                if !out_exit_code.is_null() {
                    unsafe { out_exit_code.write(code) };
                }
                return 1;
            }
            if status != 0 {
                return 2;
            }
        }
        return 0;
    }))
    .unwrap_or(2);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Requests that the next caller-driven native-loop pump report exit. Starts no thread and destroys neither windows nor the loop. Returns false for NULL, wrong-thread or destroyed handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_native_event_loop_exit(
    event_loop: *mut FfiNativeEventLoopHandle,
) -> bool {
    let Some(pointer) = ffi_native_event_loop_pointer(event_loop) else {
        return false;
    };
    let Some(owner) = (unsafe { pointer.as_ref() }) else {
        return false;
    };
    owner.exit_requested.set(true);
    return true;
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Destroys one native window on its creator thread, invalidating its directly held borrowed carriers and leaving a tombstone in its parent loop. Returns false without changing the window during event dispatch, for NULL, wrong-thread or already-destroyed handles, or while an SDL WGPU frame is open. A backend teardown failure returns false after consuming the window. After a completed teardown the pointer is an invalid C handle and must not be reused."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_native_window(window: *mut FfiNativeWindowHandle) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_native_window_pointer(window) else {
            return false;
        };
        let Some(owner) = (unsafe { pointer.as_ref() }) else {
            return false;
        };
        let Some(parent) = (unsafe { owner.parent.as_ref() }) else {
            return false;
        };
        if parent.magic.get() != FFI_NATIVE_EVENT_LOOP_MAGIC
            || parent.created_thread != std::thread::current().id()
            || parent.dispatch_active.get()
        {
            return false;
        }
        #[cfg(feature = "host-sdl")]
        {
            let backend = owner.backend.try_borrow().ok();
            if backend
                .as_ref()
                .and_then(|backend| backend.as_ref())
                .is_some_and(|backend| match backend {
                    FfiNativeWindowBackend::Sdl(host) => host
                        .try_borrow()
                        .ok()
                        .is_some_and(|host| flight_host_sdl::is_sdl_host_wgpu_frame_open(&host)),
                    #[cfg(feature = "host-winit")]
                    FfiNativeWindowBackend::Winit(_) => false,
                    #[cfg(test)]
                    FfiNativeWindowBackend::Test => false,
                })
            {
                return false;
            }
        }
        let Ok(mut carriers) = owner.carriers.try_borrow_mut() else {
            return false;
        };
        let Ok(mut backend_slot) = owner.backend.try_borrow_mut() else {
            return false;
        };
        let Some(backend) = backend_slot.take() else {
            return false;
        };
        drop(backend_slot);
        ffi_destroy_native_window_carriers(&mut carriers);
        drop(carriers);
        let destroyed = ffi_destroy_native_window_backend(backend);
        let Ok(mut windows) = parent.windows.try_borrow_mut() else {
            return false;
        };
        let Some(slot) = windows.iter_mut().find(|slot| slot.id == owner.id) else {
            return false;
        };
        slot.live = false;
        slot.pointer = std::ptr::null_mut();
        owner.magic.set(0);
        unsafe { drop(Box::from_raw(pointer)) };
        return destroyed;
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Calls flight_destroy_native_window. NULL is accepted. A refused destroy leaves the live window owned by the caller, which must retry after dispatch or frame completion."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_native_window(window: *mut FfiNativeWindowHandle) {
    if !window.is_null() {
        let _ = unsafe { flight_destroy_native_window(window) };
    }
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Destroys a direct native event-loop owner on its creator thread only when no dispatch is active and every child window has been destroyed. Returns false for NULL, wrong-thread or destroyed handles, dispatch reentrancy, or any live window. After true, the event-loop pointer and every window pointer previously owned by it follow ordinary invalid C handle rules and must not be used again."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_native_event_loop(
    event_loop: *mut FfiNativeEventLoopHandle,
) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_native_event_loop_pointer(event_loop) else {
            return false;
        };
        let Some(owner) = (unsafe { pointer.as_ref() }) else {
            return false;
        };
        if owner.dispatch_active.get()
            || owner
                .windows
                .try_borrow()
                .ok()
                .is_none_or(|windows| windows.iter().any(|window| window.live))
        {
            return false;
        }
        owner.magic.set(0);
        unsafe { drop(Box::from_raw(pointer)) };
        return true;
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Calls flight_destroy_native_event_loop. NULL is accepted. A refused destroy leaves the loop owned by the caller, which must destroy live windows or return from dispatch before retrying."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_native_event_loop(event_loop: *mut FfiNativeEventLoopHandle) {
    if !event_loop.is_null() {
        let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
    }
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_app_loop_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostAppLoopCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_input_ingress_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostInputIngressCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_input_source(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::InputIngressSource {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_gl_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostGlCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_wgpu_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostWgpuCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_wgpu_device(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::WgpuDevice {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_surface(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::SurfaceRef {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_surface_resize_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostSurfaceResizeCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_surface_display_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostSurfaceDisplayCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_attach_capability(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostWindowAttachCapability {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_capabilities(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::HostWindowCapabilities {
    return ffi_get_native_window_carrier(window);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_handle(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::NativeWindowHandle {
    return ffi_get_native_window_carrier(window);
}
