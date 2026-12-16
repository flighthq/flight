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
    // The shared SDL loop every SDL window of this owner is created on. It is claimed by the first
    // window and released with the owner, so windows come and go while the loop stays live.
    #[cfg(feature = "host-sdl")]
    sdl_event_loop: std::cell::RefCell<Option<flight_host_sdl::SdlEventLoop>>,
    // The shared winit loop every winit window of this owner is created on, claimed by the first
    // window and released with the owner. winit refuses a second loop for the life of the process.
    #[cfg(feature = "host-winit")]
    winit_event_loop: std::cell::RefCell<Option<flight_host_winit::WinitEventLoop>>,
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
    pointer_lock: std::cell::RefCell<Option<FfiPointerLockChange>>,
    // Set once this window's backend reports exit (its close was accepted). The loop stops pumping
    // it, and the caller destroys it while the loop's other windows keep running.
    exit_code: std::cell::Cell<Option<i32>>,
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
        #[cfg(feature = "host-sdl")]
        sdl_event_loop: std::cell::RefCell::new(None),
        #[cfg(feature = "host-winit")]
        winit_event_loop: std::cell::RefCell::new(None),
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
        pointer_lock: std::cell::RefCell::new(None),
        exit_code: std::cell::Cell::new(None),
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

// SDL enqueues the command when the capability is called. Winit applies it immediately.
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
#[doc = "flight-ffi contract|Requests pointer lock (true) or release (false) on this window. False rejects an invalid or wrong-thread window or an unread previous request. Pump and poll for the actual outcome."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_native_window_pointer_lock(
    window: *const FfiNativeWindowHandle,
    enabled: bool,
) -> bool {
    return std::panic::catch_unwind(|| ffi_request_pointer_lock(window, enabled))
        .is_ok_and(|result| result.is_some());
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Polls without blocking. -2 means invalid window or no request, -1 pending. Consumes a completed outcome once: 0 success, 1 unavailable, 2 denied, 3 failed, 4 target missing."]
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

// Pumps one window of a shared loop on its own, recording its exit like the loop pump does, so a
// per-window owner never pumps or ends its sibling windows. Returns the window's
// (status, exit code), with status 1 once it has exited, or None for a refused or reentrant call.
fn ffi_pump_one_native_window(window: *mut FfiNativeWindowHandle) -> Option<(u32, i32)> {
    let pointer = ffi_native_window_pointer(window)?;
    let owner = unsafe { pointer.as_ref() }?;
    if let Some(code) = owner.exit_code.get() {
        return Some((1, code));
    }
    let parent = unsafe { owner.parent.as_ref() }?;
    if parent.dispatch_active.replace(true) {
        return None;
    }
    let _claim = FfiNativeDispatchClaim(&parent.dispatch_active);
    let (status, code) = ffi_pump_native_window(pointer)?;
    if status == 1 {
        owner.exit_code.set(Some(code));
    }
    return Some((status, code));
}

// Asks one window's backend to exit at its next pump without touching its loop's other windows.
fn ffi_request_native_window_exit(window: *mut FfiNativeWindowHandle) -> bool {
    let Some(owner) =
        ffi_native_window_pointer(window).and_then(|pointer| unsafe { pointer.as_ref() })
    else {
        return false;
    };
    let Ok(backend) = owner.backend.try_borrow() else {
        return false;
    };
    return match backend.as_ref() {
        #[cfg(feature = "host-sdl")]
        Some(FfiNativeWindowBackend::Sdl(host)) => host
            .try_borrow()
            .is_ok_and(|host| flight_host_sdl::request_sdl_host_exit(&host).is_ok()),
        #[cfg(feature = "host-winit")]
        Some(FfiNativeWindowBackend::Winit(_)) => false,
        #[cfg(test)]
        Some(FfiNativeWindowBackend::Test) => true,
        None => false,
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
#[doc = "flight-ffi contract|Pumps every open window in a directly owned native event loop once on its creator thread without blocking, routing each native event to the window it names. Native callbacks and portable input dispatch run synchronously during this call; rendering and presentation remain caller driven after it returns. A window whose close is accepted stops being pumped and reports false from flight_is_native_window_open; destroy it while the loop's other windows keep running. Returns 0 to continue, 1 when exit was requested or every live window has exited, and 2 for NULL, wrong-thread, destroyed or reentrant calls or backend failure. On 1, writes the last exiting window's code (0 for a requested exit) to optional out_exit_code."]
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
        let mut open = 0_usize;
        let mut last_exit: Option<i32> = None;
        for window in windows.iter().filter(|window| window.live) {
            let Some(window_owner) = (unsafe { window.pointer.as_ref() }) else {
                return 2;
            };
            if let Some(code) = window_owner.exit_code.get() {
                last_exit = Some(code);
                continue;
            }
            let Some((status, code)) = ffi_pump_native_window(window.pointer) else {
                return 2;
            };
            match status {
                0 => open += 1,
                1 => {
                    window_owner.exit_code.set(Some(code));
                    last_exit = Some(code);
                }
                _ => return 2,
            }
        }
        if open == 0
            && let Some(code) = last_exit
        {
            if !out_exit_code.is_null() {
                unsafe { out_exit_code.write(code) };
            }
            return 1;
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
#[doc = "flight-ffi contract|Lends the platform handles of a native window's own SDL or winit window as a v1 FlightNativeWindowDescriptor: kind 1 Xlib (display is the Display pointer, window the Window id, plus screen and visual_id), 2 XCB (display is the xcb_connection_t pointer, window the xcb_window_t), 3 Wayland (display is the wl_display pointer, window the wl_surface pointer), or 4 Android (window is the borrowed ANativeWindow pointer). Pointer-width values are copied losslessly into uintptr_t fields. out->struct_size must be at least the v1 size; only the v1 fields after struct_size are written and trailing bytes are left alone. The values are borrowed: Flight keeps owning the window, the caller must not destroy, release or retain them, uses them only on the window's creating thread, and they become invalid on surface loss or window destruction. A record lent this way is accepted by flight_create_caller_wgpu_context. Returns false and writes nothing for NULL out, a too-small struct_size, a NULL, destroyed, wrong-thread or foreign window, or a platform with no v1 tag."]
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
        let pointer = ffi_native_window_pointer(window)?;
        let owner = unsafe { pointer.as_ref() }?;
        let backend = owner.backend.try_borrow().ok()?;
        return match backend.as_ref()? {
            #[cfg(feature = "host-sdl")]
            FfiNativeWindowBackend::Sdl(host) => {
                let host = host.try_borrow().ok()?;
                ffi_native_window_descriptor_fields(
                    flight_host_sdl::get_sdl_host_display_handle(&host).ok()?.as_raw(),
                    flight_host_sdl::get_sdl_host_window_handle(&host).ok()?.as_raw(),
                )
            }
            #[cfg(feature = "host-winit")]
            FfiNativeWindowBackend::Winit(host) => {
                let host = host.try_borrow().ok()?;
                ffi_native_window_descriptor_fields(
                    flight_host_winit::get_winit_host_display_handle(&host).ok()?.as_raw(),
                    flight_host_winit::get_winit_host_window_handle(&host).ok()?.as_raw(),
                )
            }
            #[cfg(test)]
            FfiNativeWindowBackend::Test => None,
        };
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
            || owner.backend.try_borrow().ok()?.is_none()
        {
            return None;
        }
        let wgpu = ffi_native_window_carrier_value::<flight_sdk::HostWgpuCapability>(owner)?;
        let device = ffi_native_window_carrier_value::<flight_sdk::WgpuDevice>(owner)?;
        let surface = ffi_native_window_carrier_value::<flight_sdk::SurfaceRef>(owner)?;
        let screen = flight_sdk::create_wgpu_screen_render_target(&wgpu, &device, &surface, None);
        let target =
            flight_sdk::WgpuRenderTarget::Screen(std::sync::Arc::new(std::sync::RwLock::new(screen)));
        ffi_native_window_lend(pointer, target)?;
        return Some(());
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
            .is_some_and(|owner| owner.exit_code.get().is_none());
    }))
    .unwrap_or(false);
}
