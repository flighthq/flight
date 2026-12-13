//! Desktop display sleep inhibition for a winit host.
//! flight-compiler: target-native

use flight_host::ProviderRef;
use flight_power::HostPowerCapabilities;
use winit::window::Window;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use {
    flight_power::{
        HostPowerKeepAwakeCapability, PowerKeepAwakeAcquireReason, PowerKeepAwakeAcquireResult,
        PowerKeepAwakeMode, PowerKeepAwakeReleaseReason, PowerKeepAwakeReleaseResult,
    },
    std::sync::{Arc, Mutex},
};

#[cfg(target_os = "linux")]
mod platform {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;
    use x11rb::protocol::screensaver;
    use x11rb::rust_connection::RustConnection;

    pub(super) struct DisplayInhibitor(RustConnection);

    impl DisplayInhibitor {
        pub(super) fn open(window: &Window) -> Option<Self> {
            // An XWayland connection would only cover its X server, even when DISPLAY is set.
            if !matches!(
                window.window_handle().ok()?.as_raw(),
                RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)
            ) {
                return None;
            }
            let (connection, _) = x11rb::connect(None).ok()?;
            let version = screensaver::query_version(&connection, 1, 1)
                .ok()?
                .reply()
                .ok()?;
            // Suspend was introduced in version 1.1 of the X screen saver extension.
            return ((version.server_major_version, version.server_minor_version) >= (1, 1))
                .then_some(Self(connection));
        }

        pub(super) fn acquire(&mut self) -> bool {
            return screensaver::suspend(&self.0, 1).is_ok_and(|request| request.check().is_ok());
        }

        pub(super) fn release(&mut self) -> bool {
            return screensaver::suspend(&self.0, 0).is_ok_and(|request| request.check().is_ok());
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{c_char, c_void};
    use std::ptr;

    use winit::window::Window;

    const UTF8: u32 = 0x0800_0100;
    const ASSERTION_LEVEL_ON: u32 = 255;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            allocator: *const c_void,
            value: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFRelease(value: *const c_void);
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: *const c_void,
            level: u32,
            name: *const c_void,
            out: *mut u32,
        ) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
    }

    pub(super) struct DisplayInhibitor(Option<u32>);

    impl DisplayInhibitor {
        pub(super) fn open(_window: &Window) -> Option<Self> {
            return Some(Self(None));
        }

        pub(super) fn acquire(&mut self) -> bool {
            // SAFETY: the C strings are NUL-terminated, and every created CFString is released.
            unsafe {
                let kind = CFStringCreateWithCString(
                    ptr::null(),
                    c"PreventUserIdleDisplaySleep".as_ptr(),
                    UTF8,
                );
                if kind.is_null() {
                    return false;
                }
                let name = CFStringCreateWithCString(ptr::null(), c"Flight display".as_ptr(), UTF8);
                let mut id = 0;
                let acquired = !name.is_null()
                    && IOPMAssertionCreateWithName(kind, ASSERTION_LEVEL_ON, name, &mut id) == 0;
                if !name.is_null() {
                    CFRelease(name);
                }
                CFRelease(kind);
                self.0 = acquired.then_some(id);
                return acquired;
            }
        }

        pub(super) fn release(&mut self) -> bool {
            if let Some(id) = self.0 {
                // SAFETY: the identifier was assigned to this process by IOKit.
                if unsafe { IOPMAssertionRelease(id) } != 0 {
                    return false;
                }
                self.0 = None;
            }
            return true;
        }
    }

    impl Drop for DisplayInhibitor {
        fn drop(&mut self) {
            let _ = self.release();
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::ffi::c_void;

    use winit::window::Window;

    const REASON_CONTEXT_VERSION: u32 = 0;
    const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 1;
    const POWER_REQUEST_DISPLAY_REQUIRED: i32 = 0;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DetailedReason {
        localized_reason_module: *mut c_void,
        localized_reason_id: u32,
        reason_string_count: u32,
        reason_strings: *mut *mut u16,
    }

    #[repr(C)]
    union RequestReason {
        detailed: DetailedReason,
        simple: *mut u16,
    }

    #[repr(C)]
    struct ReasonContext {
        version: u32,
        flags: u32,
        reason: RequestReason,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn PowerCreateRequest(context: *const ReasonContext) -> *mut c_void;
        fn PowerSetRequest(request: *mut c_void, kind: i32) -> i32;
        fn PowerClearRequest(request: *mut c_void, kind: i32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    pub(super) struct DisplayInhibitor(Option<usize>);

    impl DisplayInhibitor {
        pub(super) fn open(_window: &Window) -> Option<Self> {
            return Some(Self(None));
        }

        pub(super) fn acquire(&mut self) -> bool {
            let mut reason = "Flight display"
                .encode_utf16()
                .chain([0])
                .collect::<Vec<_>>();
            let context = ReasonContext {
                version: REASON_CONTEXT_VERSION,
                flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                reason: RequestReason {
                    simple: reason.as_mut_ptr(),
                },
            };
            // SAFETY: the Windows reason context points to a live, NUL-terminated Unicode string.
            let request = unsafe { PowerCreateRequest(&context) };
            if request.is_null() || request.addr() == usize::MAX {
                return false;
            }
            // SAFETY: the handle is owned by this inhibitor. Closing it clears its requests.
            if unsafe { PowerSetRequest(request, POWER_REQUEST_DISPLAY_REQUIRED) } == 0 {
                unsafe { CloseHandle(request) };
                return false;
            }
            self.0 = Some(request.addr());
            return true;
        }

        pub(super) fn release(&mut self) -> bool {
            if let Some(handle) = self.0 {
                // SAFETY: this inhibitor owns the live Windows power request handle.
                let request = std::ptr::without_provenance_mut(handle);
                if unsafe { PowerClearRequest(request, POWER_REQUEST_DISPLAY_REQUIRED) } == 0 {
                    return false;
                }
                // SAFETY: the inhibitor now releases its sole handle to the cleared request.
                unsafe { CloseHandle(request) };
                self.0 = None;
            }
            return true;
        }
    }

    impl Drop for DisplayInhibitor {
        fn drop(&mut self) {
            if !self.release()
                && let Some(handle) = self.0.take()
            {
                // SAFETY: closing the remaining owned handle drops its associated power request.
                unsafe { CloseHandle(std::ptr::without_provenance_mut(handle)) };
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn create_winit_power_capabilities(
    provider: &ProviderRef,
    window: &Window,
) -> HostPowerCapabilities {
    let Some(backend) = platform::DisplayInhibitor::open(window) else {
        return HostPowerCapabilities::default();
    };
    let state = Arc::new(Mutex::new(Some((backend, false))));
    let acquire = state.clone();
    let release = state.clone();
    let active = state.clone();
    return HostPowerCapabilities {
        keep_awake: Some(HostPowerKeepAwakeCapability {
            acquire: Arc::new(move |mode| {
                let state = acquire.clone();
                Box::pin(async move {
                    let mut state = state.lock().unwrap();
                    let reason = match state.as_mut() {
                        Some((backend, held))
                            if mode == PowerKeepAwakeMode::PreventDisplaySleep =>
                        {
                            if *held || backend.acquire() {
                                *held = true;
                                PowerKeepAwakeAcquireReason::Ok
                            } else {
                                PowerKeepAwakeAcquireReason::Failed
                            }
                        }
                        _ => PowerKeepAwakeAcquireReason::Unavailable,
                    };
                    return PowerKeepAwakeAcquireResult { reason };
                })
            }),
            destroy: Some(Arc::new(move || {
                // Dropping the backend releases its display-server connection or native request.
                let _ = state.lock().unwrap().take();
            })),
            is_active: Arc::new(move || {
                active
                    .lock()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|(_, held)| *held)
            }),
            provider: provider.clone(),
            release: Arc::new(move || {
                let state = release.clone();
                Box::pin(async move {
                    let mut state = state.lock().unwrap();
                    let reason = match state.as_mut() {
                        Some((backend, held)) if *held => {
                            if backend.release() {
                                *held = false;
                                PowerKeepAwakeReleaseReason::Ok
                            } else {
                                PowerKeepAwakeReleaseReason::Failed
                            }
                        }
                        _ => PowerKeepAwakeReleaseReason::Inactive,
                    };
                    return PowerKeepAwakeReleaseResult { reason };
                })
            }),
        }),
        ..HostPowerCapabilities::default()
    };
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) fn create_winit_power_capabilities(
    _provider: &ProviderRef,
    _window: &Window,
) -> HostPowerCapabilities {
    return HostPowerCapabilities::default();
}
