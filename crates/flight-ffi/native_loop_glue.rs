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

use flight_host_native_loop as native_loop;
use native_loop::NativeWindowCreationFailure as FfiWindowFailure;
use native_loop::NativeBackendKind as FfiNativeBackendKind;

#[repr(C, align(256))]
struct FfiNativeEventLoopOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    event_loop: native_loop::NativeEventLoop,
    failure: std::cell::RefCell<Option<FfiWindowFailure>>,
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
    window: native_loop::NativeWindow,
    carriers: std::cell::RefCell<Vec<Box<FfiNativeWindowCarrier>>>,
    pointer_lock: std::cell::RefCell<Option<FfiPointerLockChange>>,
}

fn ffi_window_or_identity(window: *const FfiNativeWindowHandle) -> Option<*mut FfiNativeWindowOwner> {
    return ffi_native_window_pointer(window).or_else(|| {
        let carrier = ffi_checked_window_carrier(window.cast::<flight_sdk::NativeWindowHandle>())?;
        return Some(unsafe { carrier.as_ref() }?.window);
    });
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
        || !native_loop::is_native_window_live(&owner.window)
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_create_native_event_loop(backend: FfiNativeBackendKind) -> *mut FfiNativeEventLoopHandle {
    let pointer = Box::into_raw(Box::new(FfiNativeEventLoopOwner {
        magic: std::cell::Cell::new(FFI_NATIVE_EVENT_LOOP_MAGIC),
        created_thread: std::thread::current().id(),
        event_loop: native_loop::create_native_event_loop(backend),
        failure: std::cell::RefCell::new(None),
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
        .is_some_and(|owner| native_loop::accepts_native_window(&owner.event_loop, backend));
}

fn ffi_create_native_window(window: native_loop::NativeWindow) -> Option<*mut FfiNativeWindowOwner> {
    let pointer = Box::into_raw(Box::new(FfiNativeWindowOwner {
        magic: std::cell::Cell::new(FFI_NATIVE_WINDOW_MAGIC),
        created_thread: std::thread::current().id(),
        window,
        carriers: std::cell::RefCell::new(Vec::new()),
        pointer_lock: std::cell::RefCell::new(None),
    }));
    return Some(pointer);
}

#[cfg(test)]
fn ffi_create_test_native_window(event_loop: *mut FfiNativeEventLoopHandle) -> Option<*mut FfiNativeWindowOwner> {
    let owner = unsafe { ffi_native_event_loop_pointer(event_loop)?.as_ref() }?;
    return ffi_create_native_window(native_loop::create_test_native_window(&owner.event_loop)?);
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

// On the creator thread SDL and winit both apply the change in the capability call; SDL enqueues
// it for the next pump only when called from another thread.
// Keep just one result per window so a later request cannot overwrite an unread outcome.
type FfiPointerLockChange = std::pin::Pin<Box<dyn std::future::Future<Output = i32>>>;

fn ffi_request_pointer_lock(window: *const FfiNativeWindowHandle, enabled: bool) -> Option<()> {
    let pointer = ffi_native_window_pointer(window)?;
    let owner = unsafe { pointer.as_ref() }?;
    let mut slot = owner.pointer_lock.try_borrow_mut().ok()?;
    if slot.is_some() {
        return None;
    }
    let capability = ffi_native_window_carrier_value::<flight_sdk::HostInputPointerLockCapability>(owner)?;
    let change: FfiPointerLockChange = if enabled {
        let target = ffi_native_window_carrier_value::<flight_sdk::Ref<flight_sdk::InputTargetHandle>>(owner)?;
        let target = target.try_read().ok()?;
        let result = (capability.request)(&target);
        Box::pin(async move { result.await.reason as i32 })
    } else {
        let result = (capability.exit)();
        Box::pin(async move {
            match result.await.reason {
                flight_sdk::InputPointerLockExitReason::Ok => 0,
                flight_sdk::InputPointerLockExitReason::ApiUnavailable => 1,
                flight_sdk::InputPointerLockExitReason::OperationFailed => 3,
            }
        })
    };
    *slot = Some(change);
    return Some(());
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Requests pointer lock (true) or release (false) on this window and returns true when the request is accepted; poll then collects its outcome. On the window's creator thread SDL and winit apply the change in the call, so the outcome is ready to poll at once; from another thread it settles on a later pump. Returns false and requests nothing for an invalid or wrong-thread window, or while an earlier outcome is still unread."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_native_window_pointer_lock(
    window: *const FfiNativeWindowHandle,
    enabled: bool,
) -> bool {
    return std::panic::catch_unwind(|| ffi_request_pointer_lock(window, enabled))
        .is_ok_and(|result| result.is_some());
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Polls without blocking and consumes a completed outcome once: 0 success, 1 unavailable, 2 denied, 3 failed, 4 target missing. Returns -1 while the request is still pending (only for a request made off the creator thread and not yet pumped), and -2 for an invalid window or when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_native_window_pointer_lock(
    window: *const FfiNativeWindowHandle,
) -> i32 {
    return std::panic::catch_unwind(|| {
        let pointer = ffi_native_window_pointer(window)?;
        let owner = unsafe { pointer.as_ref() }?;
        let mut slot = owner.pointer_lock.try_borrow_mut().ok()?;
        let mut change = slot.take()?;
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match change.as_mut().poll(&mut context) {
            std::task::Poll::Ready(reason) => Some(reason),
            std::task::Poll::Pending => {
                *slot = Some(change);
                Some(-1)
            }
        }
    }).unwrap_or(Some(3)).unwrap_or(-2);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|True from an accepted lock or release request until poll collects its outcome, including an outcome that settled in the request call. Never polls or consumes the outcome. False for an invalid or wrong-thread window, and when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_native_window_pointer_lock_pending(
    window: *const FfiNativeWindowHandle,
) -> bool {
    let Some(pointer) = ffi_native_window_pointer(window) else { return false };
    let owner = unsafe { &*pointer };
    owner.pointer_lock.try_borrow().is_ok_and(|slot| slot.is_some())
}

// Both desktop hosts capture the complete ordered preference list at creation.
fn ffi_preferred_locale(
    handle: *const flight_sdk::HostAppLocaleCapability,
    index: u32,
) -> *mut std::ffi::c_char {
    let Some(locale) = ffi_resolve_native_window_carrier(handle) else {
        return std::ptr::null_mut();
    };
    return (locale.get_preferred_system_languages)()
        .into_iter()
        .nth(index as usize)
        .and_then(|tag| std::ffi::CString::new(tag).ok())
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

fn ffi_native_window_carrier_value<T: Clone + 'static>(owner: &FfiNativeWindowOwner) -> Option<T> {
    let carriers = owner.carriers.try_borrow().ok()?;
    return carriers
        .iter()
        .find_map(|carrier| return carrier.value.downcast_ref::<T>().cloned());
}

fn ffi_checked_window_carrier<T: 'static>(handle: *const T) -> Option<*mut FfiNativeWindowCarrier> {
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
        || !native_loop::is_native_window_live(&window.window)
    {
        return None;
    }
    return carrier.value.is::<T>().then_some(pointer);
}

fn ffi_resolve_native_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    let carrier = unsafe { ffi_checked_window_carrier(handle)?.as_ref() }?;
    return carrier.value.downcast_ref::<T>().cloned();
}

fn ffi_native_owned_string(message: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(message.replace('\0', " "))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

unsafe fn ffi_finish_window_creation(
    event_loop: *mut FfiNativeEventLoopHandle,
    out_error: *mut *mut std::ffi::c_char,
    result: std::thread::Result<Result<*mut FfiNativeWindowHandle, FfiWindowFailure>>,
    panic_message: &'static str,
) -> *mut FfiNativeWindowHandle {
    let (window, failure) = match result {
        Ok(Ok(window)) => (window, None),
        Ok(Err(failure)) => (std::ptr::null_mut(), Some(failure)),
        Err(_) => (std::ptr::null_mut(), Some(FfiWindowFailure::local("panic", panic_message))),
    };
    if !out_error.is_null() {
        unsafe { out_error.write(failure.as_ref().map_or(std::ptr::null_mut(), |f| ffi_native_owned_string(&f.diagnostic))) };
    }
    if let Some(owner) = ffi_native_event_loop_pointer(event_loop) {
        unsafe { &*owner }.failure.replace(failure);
    }
    window
}

// Why the loop's last pump returned unavailable, for the SDL host failure explanation.
#[cfg(feature = "host-sdl")]
fn ffi_get_native_event_loop_pump_failure(event_loop: *mut FfiNativeEventLoopHandle) -> String {
    return ffi_native_event_loop_pointer(event_loop)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .and_then(|owner| native_loop::get_native_event_loop_pump_failure(&owner.event_loop))
        .unwrap_or_else(|| "the native event loop was refused: destroyed or used off its creator thread".to_string());
}

#[cfg(feature = "host-sdl")]
fn ffi_get_native_window_pump_failure(window: *mut FfiNativeWindowHandle) -> String {
    return ffi_native_window_pointer(window)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .and_then(|owner| native_loop::get_native_window_pump_failure(&owner.window))
        .unwrap_or_else(|| "the native window was refused: destroyed or used off its creator thread".to_string());
}

#[cfg(feature = "host-sdl")]
fn ffi_pump_one_native_window(window: *mut FfiNativeWindowHandle, timeout_ms: u32) -> Option<(u32, i32)> {
    let owner = unsafe { ffi_native_window_pointer(window)?.as_ref() }?;
    return match native_loop::pump_native_window_timeout(&owner.window, timeout_ms) {
        native_loop::NativePumpStatus::Continue => Some((0, 0)),
        native_loop::NativePumpStatus::Exit(code) => Some((1, code)),
        native_loop::NativePumpStatus::Unavailable => None,
    };
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Requests exit of this window on its creator thread. The next pump records its exit without stopping sibling windows. Returns false for an invalid or busy window."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_native_window_exit(window: *mut FfiNativeWindowHandle) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ffi_native_window_pointer(window)
            .and_then(|pointer| unsafe { pointer.as_ref() })
            .is_some_and(|owner| native_loop::request_native_window_exit(&owner.window))
    })).unwrap_or(false);
}



#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Pumps every open window in a directly owned native event loop once on its creator thread without blocking, routing each native event to the window it names. Native callbacks and portable input dispatch run synchronously during this call; rendering and presentation remain caller driven after it returns. A window whose close is accepted stops being pumped and reports false from flight_is_native_window_open; destroy it while the loop's other windows keep running. Returns 0 to continue, 1 when exit was requested or every live window has exited, and 2 for NULL, wrong-thread, destroyed or reentrant calls or backend failure. On 1, writes the last exiting window's code (0 for a requested exit) to optional out_exit_code."]
#[doc = "flight-ffi nullable|out_exit_code"]
#[doc = "flight-ffi lowering|param|out_exit_code|out-values|out_exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_native_event_loop(
    event_loop: *mut FfiNativeEventLoopHandle,
    out_exit_code: *mut i32,
) -> u32 {
    return unsafe { flight_pump_native_event_loop_timeout(event_loop, 0, out_exit_code) };
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Waits at most timeout_ms for the first event and then pumps every open window once. Zero polls. Returns the same status as flight_pump_native_event_loop."]
#[doc = "flight-ffi nullable|out_exit_code"]
#[doc = "flight-ffi lowering|param|out_exit_code|out-values|out_exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_native_event_loop_timeout(
    event_loop: *mut FfiNativeEventLoopHandle,
    timeout_ms: u32,
    out_exit_code: *mut i32,
) -> u32 {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_native_event_loop_pointer(event_loop) else {
            return 2;
        };
        let Some(owner) = (unsafe { pointer.as_ref() }) else {
            return 2;
        };
        return match native_loop::pump_native_event_loop_timeout(&owner.event_loop, timeout_ms) {
            native_loop::NativePumpStatus::Continue => 0,
            native_loop::NativePumpStatus::Exit(code) => {
                if !out_exit_code.is_null() {
                    unsafe { out_exit_code.write(code) };
                }
                1
            }
            native_loop::NativePumpStatus::Unavailable => 2,
        };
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
    return native_loop::request_native_event_loop_exit(&owner.event_loop);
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
        let Ok(mut carriers) = owner.carriers.try_borrow_mut() else {
            return false;
        };
        if !native_loop::destroy_native_window_with(&owner.window, || {
            carriers.clear();
        }) {
            return false;
        }
        drop(carriers);
        owner.magic.set(0);
        unsafe { drop(Box::from_raw(pointer)) };
        return true;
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
        if !native_loop::destroy_native_event_loop(&owner.event_loop) {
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
#[doc = "flight-ffi contract|Accepts a native window or the identity lent by flight_get_sdl_host_native_window or flight_get_winit_host_native_window. Lends its platform handles as a v1 FlightNativeWindowDescriptor: kind 1 Xlib (display is the Display pointer, window the Window id, plus screen and visual_id), 2 XCB (display is the xcb_connection_t pointer, window the xcb_window_t), 3 Wayland (display is the wl_display pointer, window the wl_surface pointer), 4 Android (ANativeWindow), 5 Win32 (HWND) or 6 AppKit (NSView). The last three use window alone. Pointer-width values are copied losslessly into uintptr_t fields. out->struct_size must be at least the v1 size; only the v1 fields after struct_size are written and trailing bytes are left alone. The values are borrowed: Flight keeps owning the window, the caller must not destroy, release or retain them, uses them only on the window's creating thread, and they become invalid on surface loss or window destruction. Caller-WGPU import is limited to its supported descriptor kinds. Returns false and writes nothing for NULL out, a too-small struct_size, a NULL, destroyed, wrong-thread or foreign window, or a platform with no v1 tag."]
#[doc = "flight-ffi nullable|out"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_descriptor(
    window: *const FfiNativeWindowHandle,
    out: *mut FlightNativeWindowDescriptor,
) -> bool {
    let Some(out) = (unsafe { out.as_mut() }) else {
        return false;
    };
    if (out.struct_size as usize) < std::mem::size_of::<FlightNativeWindowDescriptor>() {
        return false;
    }
    let lent = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let pointer = ffi_window_or_identity(window)?;
        let owner = unsafe { pointer.as_ref() }?;
        #[cfg(feature = "host-sdl")]
        if let Some(host) = native_loop::borrow_sdl_native_window(&owner.window) {
            return ffi_native_window_descriptor_fields(
                flight_host_sdl::get_sdl_host_display_handle(&host).ok()?.as_raw(),
                flight_host_sdl::get_sdl_host_window_handle(&host).ok()?.as_raw(),
            );
        }
        #[cfg(feature = "host-winit")]
        if let Some(host) = native_loop::borrow_winit_native_window(&owner.window) {
            return ffi_native_window_descriptor_fields(
                flight_host_winit::get_winit_host_display_handle(&host).ok()?.as_raw(),
                flight_host_winit::get_winit_host_window_handle(&host).ok()?.as_raw(),
            );
        }
        return None::<(u32, usize, usize, i32, u32)>;
    }));
    let Ok(Some((kind, display, window, screen, visual_id))) = lent else {
        return false;
    };
    out.kind = kind;
    out.display = display;
    out.window = window;
    out.auxiliary = 0;
    out.screen = screen;
    out.visual_id = visual_id;
    return true;
}

// The v1 tag and fields for one raw display/window pair, or None for a platform v1 has no tag for.
// Every pointer and id is pointer width or narrower, so the uintptr_t fields carry it losslessly.
#[allow(unreachable_code, unused_variables)]
fn ffi_native_window_descriptor_fields(
    display: raw_window_handle::RawDisplayHandle,
    window: raw_window_handle::RawWindowHandle,
) -> Option<(u32, usize, usize, i32, u32)> {
    use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
    return match (display, window) {
        (RawDisplayHandle::Windows(_), RawWindowHandle::Win32(window)) => {
            Some((5, 0, window.hwnd.get() as usize, 0, 0))
        }
        (RawDisplayHandle::AppKit(_), RawWindowHandle::AppKit(window)) => {
            Some((6, 0, window.ns_view.as_ptr().addr(), 0, 0))
        }
        (RawDisplayHandle::Android(_), RawWindowHandle::AndroidNdk(window)) => Some((
            FFI_NATIVE_WINDOW_ANDROID,
            0,
            window.a_native_window.as_ptr().addr(),
            0,
            0,
        )),
        (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(window)) => Some((
            FFI_NATIVE_WINDOW_XLIB,
            display.display.map_or(0, |pointer| pointer.as_ptr().addr()),
            usize::try_from(window.window).ok()?,
            display.screen,
            u32::try_from(window.visual_id).ok()?,
        )),
        (RawDisplayHandle::Xcb(display), RawWindowHandle::Xcb(window)) => Some((
            FFI_NATIVE_WINDOW_XCB,
            display.connection.map_or(0, |pointer| pointer.as_ptr().addr()),
            window.window.get() as usize,
            display.screen,
            window.visual_id.map_or(0, std::num::NonZeroU32::get),
        )),
        (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(window)) => Some((
            FFI_NATIVE_WINDOW_WAYLAND,
            display.display.as_ptr().addr(),
            window.surface.as_ptr().addr(),
            0,
            0,
        )),
        _ => None,
    };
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
#[doc = "flight-ffi contract|Lends the canonical WGPU screen render target of a native window, built from the window's own WGPU capability, device and surface on first call. Every later call on the live window returns the same target token; pass it to flight_begin_wgpu_render_pass to draw and present to the window. A target made with flight_create_wgpu_screen_render_target is a different type and is not a render target. Returns NULL for NULL, destroyed, wrong-thread or GL-only windows. The window destroys the target's GPU storage when it is destroyed."]
#[doc = "flight-ffi ownership|borrowed|the native window remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_window_render_target(
    window: *const FfiNativeWindowHandle,
) -> *const flight_sdk::WgpuRenderTarget {
    let existing = ffi_get_native_window_carrier::<flight_sdk::WgpuRenderTarget>(window);
    if !existing.is_null() {
        return existing;
    }
    let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let pointer = ffi_native_window_pointer(window)?;
        let owner = unsafe { pointer.as_ref() }?;
        if owner.created_thread != std::thread::current().id()
            || !native_loop::is_native_window_live(&owner.window)
        {
            return None;
        }
        #[cfg(feature = "host-sdl")]
        if let Some(host) = native_loop::borrow_sdl_native_window(&owner.window) {
            let target = flight_host_sdl::get_sdl_host_render_target(&host)?;
            return ffi_native_window_lend(pointer, target.clone());
        }
        #[cfg(feature = "host-winit")]
        if let Some(host) = native_loop::borrow_winit_native_window(&owner.window) {
            let target = flight_host_winit::get_winit_host_render_target(&host)?;
            return ffi_native_window_lend(pointer, target.clone());
        }
        return None::<()>;
    }));
    if !matches!(created, Ok(Some(()))) {
        return std::ptr::null();
    }
    return ffi_get_native_window_carrier::<flight_sdk::WgpuRenderTarget>(window);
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

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Reports whether a native window is still open on its creator thread: false once its close was accepted during a loop pump, and for NULL, wrong-thread or destroyed handles. A closed window is no longer pumped; destroy it while the loop's other windows keep running."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_native_window_open(
    window: *const FfiNativeWindowHandle,
) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return ffi_native_window_pointer(window)
            .and_then(|pointer| unsafe { pointer.as_ref() })
            .is_some_and(|owner| native_loop::is_native_window_open(&owner.window));
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Returns the owned stage identifier (options, event-loop, sdl, video, event-pump, gamepad, thread, window, gl-context, raw-handle, surface, adapter, device, run-loop, carriers or panic) for the most recent native window creation attempt on this loop. NULL before an attempt, after success or for an invalid or wrong-thread loop. Free with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_creation_failure_stage(
    event_loop: *const FfiNativeEventLoopHandle,
) -> *mut std::ffi::c_char {
    let Some(owner) = ffi_native_event_loop_pointer(event_loop) else { return std::ptr::null_mut() };
    let failure = unsafe { &*owner }.failure.borrow();
    failure.as_ref().map_or(std::ptr::null_mut(), |f| ffi_native_owned_string(f.stage))
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Returns the owned backend message without the diagnostic prefix, empty for local validation failures for the most recent native window creation attempt on this loop. NULL before an attempt, after success or for an invalid or wrong-thread loop. Free with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_creation_failure_platform_message(
    event_loop: *const FfiNativeEventLoopHandle,
) -> *mut std::ffi::c_char {
    let Some(owner) = ffi_native_event_loop_pointer(event_loop) else { return std::ptr::null_mut() };
    let failure = unsafe { &*owner }.failure.borrow();
    failure.as_ref().map_or(std::ptr::null_mut(), |f| ffi_native_owned_string(&f.platform_message))
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|True for a live native window configured for per-pixel transparency. False for opaque, unavailable or wrong-thread windows."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_native_window_transparent(window: *const FfiNativeWindowHandle) -> bool {
    let Some(pointer) = ffi_native_window_pointer(window) else { return false; };
    let Some(owner) = (unsafe { pointer.as_ref() }) else { return false; };
    #[cfg(feature = "host-sdl")]
    if let Some(host) = native_loop::borrow_sdl_native_window(&owner.window) {
        return flight_host_sdl::is_sdl_host_transparent(&host);
    }
    #[cfg(feature = "host-winit")]
    if let Some(host) = native_loop::borrow_winit_native_window(&owner.window) {
        return flight_host_winit::is_winit_host_transparent(&host);
    }
    false
}

pub type FfiNativeWakeHandle = flight_host_platform_native::desktop::NativeWakeHandle;

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Create on the creator thread from a native window or the identity lent by flight_get_sdl_host_native_window or flight_get_winit_host_native_window. The wake handle does not keep the loop alive."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_wake|FfiNativeWakeHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_window_wake(
    window: *const FfiNativeWindowHandle,
) -> *mut FfiNativeWakeHandle {
    let wake = (|| {
        let owner = unsafe { ffi_window_or_identity(window)?.as_ref() }?;
        #[cfg(feature = "host-sdl")]
        if let Some(host) = native_loop::borrow_sdl_native_window(&owner.window) {
            return host.wake_handle();
        }
        #[cfg(feature = "host-winit")]
        if let Some(host) = native_loop::borrow_winit_native_window(&owner.window) {
            return host.wake_handle();
        }
        let _ = owner;
        None
    })();
    wake.map_or(std::ptr::null_mut(), |w| Box::into_raw(Box::new(w)))
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Any thread may wake the current or next wait. Returns false once the loop is gone. Keep the wake handle live throughout the call."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_wake_native_event_loop(handle: *const FfiNativeWakeHandle) -> bool {
    std::panic::catch_unwind(|| unsafe { handle.as_ref() }.is_some_and(|w| w.wake())).unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Release the wake handle once, after all calls using it have finished. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_native_wake(handle: *mut FfiNativeWakeHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Wait for any window on this loop, without dispatch. Zero milliseconds polls once. Returns 0 for elapsed timeout, 1 for queued work, exit request or wake, 2 for unavailable, busy or wrong thread. Pump afterwards to deliver events."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_wait_native_event_loop(
    event_loop: *mut FfiNativeEventLoopHandle,
    timeout_ms: u32,
) -> u32 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_native_event_loop_pointer(event_loop) else { return 2; };
        let Some(owner) = (unsafe { pointer.as_ref() }) else { return 2; };
        match native_loop::wait_native_event_loop(&owner.event_loop, timeout_ms) {
            native_loop::NativeWaitStatus::TimedOut => 0,
            native_loop::NativeWaitStatus::Ready => 1,
            native_loop::NativeWaitStatus::Unavailable => 2,
        }
    })).unwrap_or(2)
}
