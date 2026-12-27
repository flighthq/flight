// Caller-owned native-window WGPU presentation. The platform window and its event loop remain
// outside Flight; this owner holds only the WGPU surface/device tier and the carrier values the
// ordinary surface API consumes.

const FFI_CALLER_WGPU_MAGIC: u64 = 0x464C_5747_5055_3031;

const FFI_NATIVE_WINDOW_XLIB: u32 = 1;
const FFI_NATIVE_WINDOW_XCB: u32 = 2;
const FFI_NATIVE_WINDOW_WAYLAND: u32 = 3;
#[cfg(any(target_os = "android", test, feature = "native-loop"))]
const FFI_NATIVE_WINDOW_ANDROID: u32 = 4;

/// A fixed-layout v1 native-window record. struct_size accepts this v1 size or a larger future
/// record; Flight reads or writes only the v1 prefix. Pointers and numeric handles are copied, never
/// retained or released. Handed to Flight, the caller keeps every referenced object live on the
/// creating thread until suspension or destruction; lent by Flight, the values are
/// borrowed from a Flight window that keeps them live until surface loss or destruction.
#[repr(C)]
pub struct FlightNativeWindowDescriptor {
    /// Byte size of this record. V1 accepts this record's size or a larger future size.
    pub struct_size: u32,
    /// One exercised platform tag: 1 Xlib, 2 XCB, 3 Wayland, or 4 Android ANativeWindow.
    pub kind: u32,
    /// Display/connection pointer bits. Required for Wayland; optional for Xlib and XCB.
    pub display: usize,
    /// Window/surface scalar. Xlib Window, XCB xcb_window_t, or Wayland wl_surface pointer bits.
    pub window: usize,
    /// Reserved in V1 and required to be zero.
    pub auxiliary: usize,
    /// X11 screen number; zero for Wayland.
    pub screen: i32,
    /// Optional Xlib/XCB visual id; zero means unspecified.
    pub visual_id: u32,
}

const FFI_CALLER_WGPU_POWER_NONE: u32 = 0;
const FFI_CALLER_WGPU_POWER_LOW: u32 = 1;
const FFI_CALLER_WGPU_POWER_HIGH: u32 = 2;

/// Fixed-layout v1 caller-WGPU options. Width and height are nonzero physical pixels.
/// struct_size accepts this v1 size or a larger future record; Flight reads only the v1 prefix.
#[repr(C)]
pub struct FlightCallerWgpuOptions {
    /// Byte size of this record. V1 accepts this record's size or a larger future size.
    pub struct_size: u32,
    /// Nonzero WGPU backing-store width in physical pixels.
    pub width: u32,
    /// Nonzero WGPU backing-store height in physical pixels.
    pub height: u32,
    /// 0 none, 1 low power, or 2 high performance.
    pub power_preference: u32,
}

/// Opaque direct owner. A C handle is a family-tagged pointer to an aligned internal owner.
pub struct FfiCallerWgpuContextHandle {
    _private: [u8; 0],
}

#[derive(Clone, Copy, Debug)]
struct FfiCallerWgpuRawDescriptor {
    kind: u32,
    display: usize,
    window: usize,
    screen: i32,
    visual_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FfiCallerWgpuDescriptorV1 {
    struct_size: u32,
    kind: u32,
    display: usize,
    window: usize,
    auxiliary: usize,
    screen: i32,
    visual_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FfiCallerWgpuOptionsV1 {
    struct_size: u32,
    width: u32,
    height: u32,
    power_preference: u32,
}

#[repr(C, align(256))]
struct FfiCallerWgpuCarrier<T> {
    magic: u64,
    created_thread: std::thread::ThreadId,
    value: T,
}

#[repr(C, align(256))]
struct FfiCallerWgpuContextOwner {
    magic: u64,
    created_thread: std::thread::ThreadId,
    capability: Box<FfiCallerWgpuCarrier<flight_sdk::HostWgpuCapability>>,
    device: Box<FfiCallerWgpuCarrier<flight_sdk::WgpuDevice>>,
    surface: Box<FfiCallerWgpuCarrier<flight_sdk::SurfaceRef>>,
    resize: Box<FfiCallerWgpuCarrier<flight_sdk::HostSurfaceResizeCapability>>,
    host: flight_host_wgpu_window::WgpuWindowHost,
}

fn ffi_caller_wgpu_carrier<T>(
    created_thread: std::thread::ThreadId,
    value: T,
) -> Box<FfiCallerWgpuCarrier<T>> {
    return Box::new(FfiCallerWgpuCarrier {
        magic: FFI_CALLER_WGPU_MAGIC,
        created_thread,
        value,
    });
}

fn ffi_caller_wgpu_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', " "))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

unsafe fn ffi_caller_wgpu_clear_error(out_error: *mut *mut std::ffi::c_char) {
    if !out_error.is_null() {
        unsafe { out_error.write(std::ptr::null_mut()) };
    }
}

unsafe fn ffi_caller_wgpu_write_error(
    out_error: *mut *mut std::ffi::c_char,
    message: &str,
) {
    if !out_error.is_null() {
        unsafe { out_error.write(ffi_caller_wgpu_owned_c_string(message)) };
    }
}

fn ffi_caller_wgpu_parse_descriptor(
    descriptor: *const FlightNativeWindowDescriptor,
) -> Result<FfiCallerWgpuRawDescriptor, String> {
    if descriptor.is_null() {
        return Err("the native-window descriptor is NULL".to_string());
    }
    let size = unsafe { std::ptr::read_unaligned(descriptor.cast::<u32>()) } as usize;
    if size < std::mem::size_of::<FfiCallerWgpuDescriptorV1>() {
        return Err(format!(
            "native-window descriptor size {size} is smaller than v1 size {}",
            std::mem::size_of::<FfiCallerWgpuDescriptorV1>()
        ));
    }
    let raw = unsafe {
        std::ptr::read_unaligned(descriptor.cast::<FfiCallerWgpuDescriptorV1>())
    };
    if raw.auxiliary != 0 {
        return Err("native-window descriptor auxiliary is reserved and must be zero".to_string());
    }
    return Ok(FfiCallerWgpuRawDescriptor {
        kind: raw.kind,
        display: raw.display,
        window: raw.window,
        screen: raw.screen,
        visual_id: raw.visual_id,
    });
}

fn ffi_caller_wgpu_parse_options(
    options: *const FlightCallerWgpuOptions,
) -> Result<(u32, u32, wgpu::PowerPreference), String> {
    if options.is_null() {
        return Err("the caller-WGPU options are NULL".to_string());
    }
    let size = unsafe { std::ptr::read_unaligned(options.cast::<u32>()) } as usize;
    if size < std::mem::size_of::<FfiCallerWgpuOptionsV1>() {
        return Err(format!(
            "caller-WGPU options size {size} is smaller than v1 size {}",
            std::mem::size_of::<FfiCallerWgpuOptionsV1>()
        ));
    }
    let raw =
        unsafe { std::ptr::read_unaligned(options.cast::<FfiCallerWgpuOptionsV1>()) };
    if raw.width == 0 || raw.height == 0 {
        return Err("caller-WGPU width and height must be nonzero physical pixels".to_string());
    }
    let preference = match raw.power_preference {
        FFI_CALLER_WGPU_POWER_NONE => {
            wgpu::PowerPreference::None
        }
        FFI_CALLER_WGPU_POWER_LOW => {
            wgpu::PowerPreference::LowPower
        }
        FFI_CALLER_WGPU_POWER_HIGH => {
            wgpu::PowerPreference::HighPerformance
        }
        value => return Err(format!("unknown caller-WGPU power preference {value}")),
    };
    return Ok((raw.width, raw.height, preference));
}

#[cfg(target_os = "linux")]
fn ffi_caller_wgpu_surface_target(
    descriptor: FfiCallerWgpuRawDescriptor,
) -> Result<wgpu::SurfaceTargetUnsafe, String> {
    use raw_window_handle::{
        RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
        XcbDisplayHandle, XcbWindowHandle, XlibDisplayHandle, XlibWindowHandle,
    };

    let display = |address: usize| {
        std::ptr::NonNull::new(std::ptr::with_exposed_provenance_mut::<std::ffi::c_void>(
            address,
        ))
    };
    let (raw_display_handle, raw_window_handle) = match descriptor.kind {
        FFI_NATIVE_WINDOW_XLIB => {
            if descriptor.window == 0 {
                return Err("Xlib requires a nonzero Window in descriptor.window".to_string());
            }
            let window = descriptor
                .window
                .try_into()
                .map_err(|_| "the Xlib Window does not fit c_ulong".to_string())?;
            let visual_id = descriptor
                .visual_id
                .try_into()
                .map_err(|_| "the Xlib visual id does not fit c_ulong".to_string())?;
            let mut window_handle = XlibWindowHandle::new(window);
            window_handle.visual_id = visual_id;
            (
                RawDisplayHandle::Xlib(XlibDisplayHandle::new(
                    display(descriptor.display),
                    descriptor.screen,
                )),
                RawWindowHandle::Xlib(window_handle),
            )
        }
        FFI_NATIVE_WINDOW_XCB => {
            let window = u32::try_from(descriptor.window)
                .ok()
                .and_then(std::num::NonZeroU32::new)
                .ok_or_else(|| {
                    "XCB requires a nonzero 32-bit xcb_window_t in descriptor.window".to_string()
                })?;
            let mut window_handle = XcbWindowHandle::new(window);
            window_handle.visual_id = std::num::NonZeroU32::new(descriptor.visual_id);
            (
                RawDisplayHandle::Xcb(XcbDisplayHandle::new(
                    display(descriptor.display),
                    descriptor.screen,
                )),
                RawWindowHandle::Xcb(window_handle),
            )
        }
        FFI_NATIVE_WINDOW_WAYLAND => {
            let display = display(descriptor.display).ok_or_else(|| {
                "Wayland requires wl_display * in descriptor.display".to_string()
            })?;
            let surface = std::ptr::NonNull::new(
                std::ptr::with_exposed_provenance_mut::<std::ffi::c_void>(
                    descriptor.window,
                ),
            )
            .ok_or_else(|| {
                "Wayland requires wl_surface * in descriptor.window".to_string()
            })?;
            (
                RawDisplayHandle::Wayland(WaylandDisplayHandle::new(display)),
                RawWindowHandle::Wayland(WaylandWindowHandle::new(surface)),
            )
        }
        value => {
            return Err(format!(
                "native-window kind {value} is not an exercised Linux v1 tag"
            ));
        }
    };
    return Ok(wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(raw_display_handle),
        raw_window_handle,
    });
}

#[cfg(target_os = "android")]
fn ffi_caller_wgpu_surface_target(
    descriptor: FfiCallerWgpuRawDescriptor,
) -> Result<wgpu::SurfaceTargetUnsafe, String> {
    return ffi_caller_wgpu_android_target(descriptor);
}

#[cfg(any(target_os = "android", test))]
fn ffi_caller_wgpu_android_target(
    descriptor: FfiCallerWgpuRawDescriptor,
) -> Result<wgpu::SurfaceTargetUnsafe, String> {
    use raw_window_handle::{
        AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
    };
    if descriptor.kind != FFI_NATIVE_WINDOW_ANDROID || descriptor.display != 0
        || descriptor.screen != 0 || descriptor.visual_id != 0
    {
        return Err("Android requires kind 4 and zero display, screen and visual_id".into());
    }
    let window = std::ptr::NonNull::new(descriptor.window as *mut std::ffi::c_void)
        .ok_or_else(|| "Android requires a non-null ANativeWindow".to_string())?;
    return Ok(wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
        raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window)),
    });
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn ffi_caller_wgpu_surface_target(
    descriptor: FfiCallerWgpuRawDescriptor,
) -> Result<wgpu::SurfaceTargetUnsafe, String> {
    return Err(format!(
        "native-window kind {} is not exercised on this target in the v1 caller-WGPU slice",
        descriptor.kind
    ));
}

fn ffi_create_caller_wgpu_owner(
    descriptor: FfiCallerWgpuRawDescriptor,
    width: u32,
    height: u32,
    power_preference: wgpu::PowerPreference,
) -> Result<Box<FfiCallerWgpuContextOwner>, String> {
    use flight_host_wgpu_window::*;
    let target = ffi_caller_wgpu_surface_target(descriptor)?;
    // SAFETY: the C caller lends native objects until successful suspension or destruction.
    let host = unsafe { create_wgpu_window_host(target, width, height, power_preference) }?;
    let created_thread = std::thread::current().id();
    return Ok(Box::new(FfiCallerWgpuContextOwner {
        magic: FFI_CALLER_WGPU_MAGIC,
        created_thread,
        capability: ffi_caller_wgpu_carrier(created_thread, get_wgpu_window_host_capability(&host).clone()),
        device: ffi_caller_wgpu_carrier(created_thread, get_wgpu_window_host_device(&host).clone()),
        surface: ffi_caller_wgpu_carrier(created_thread, get_wgpu_window_host_surface(&host).clone()),
        resize: ffi_caller_wgpu_carrier(created_thread, get_wgpu_window_host_surface_resize_capability(&host).clone()),
        host,
    }));
}

fn ffi_caller_wgpu_context_pointer(
    context: *const FfiCallerWgpuContextHandle,
) -> Option<*mut FfiCallerWgpuContextOwner> {
    let owner = ffi_resolve_direct_handle::<FfiCallerWgpuContextOwner>(
        context.addr(),
        FFI_CALLER_WGPU_CONTEXT_TOKEN_TAG,
    )?;
    let owner_ref = unsafe { owner.as_ref() }?;
    if owner_ref.magic != FFI_CALLER_WGPU_MAGIC
        || owner_ref.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(owner);
}

fn ffi_caller_wgpu_with_context<R>(
    context: *const FfiCallerWgpuContextHandle,
    refused: R,
    use_context: impl FnOnce(&FfiCallerWgpuContextOwner) -> R,
) -> R {
    let Some(pointer) = ffi_caller_wgpu_context_pointer(context) else {
        return refused;
    };
    return use_context(unsafe { &*pointer });
}

fn ffi_caller_wgpu_carrier_token<T>(
    carrier: &FfiCallerWgpuCarrier<T>,
    tag: usize,
) -> *const T {
    let pointer = std::ptr::from_ref(carrier).cast_mut();
    return ffi_tag_direct_handle(pointer, tag)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

fn ffi_resolve_caller_wgpu_carrier<T: Clone>(
    handle: *const T,
    tag: usize,
) -> Option<T> {
    let pointer = ffi_resolve_direct_handle::<FfiCallerWgpuCarrier<T>>(handle.addr(), tag)?;
    let carrier = unsafe { pointer.as_ref() }?;
    if carrier.magic != FFI_CALLER_WGPU_MAGIC
        || carrier.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(carrier.value.clone());
}

fn ffi_resolve_caller_wgpu_capability(
    handle: *const flight_sdk::HostWgpuCapability,
) -> Option<flight_sdk::HostWgpuCapability> {
    return ffi_resolve_caller_wgpu_carrier(
        handle,
        FFI_CALLER_WGPU_CAPABILITY_TOKEN_TAG,
    );
}

fn ffi_resolve_caller_wgpu_device(
    handle: *const flight_sdk::WgpuDevice,
) -> Option<flight_sdk::WgpuDevice> {
    return ffi_resolve_caller_wgpu_carrier(handle, FFI_CALLER_WGPU_DEVICE_TOKEN_TAG);
}

fn ffi_resolve_caller_wgpu_surface(
    handle: *const flight_sdk::SurfaceRef,
) -> Option<flight_sdk::SurfaceRef> {
    return ffi_resolve_caller_wgpu_carrier(handle, FFI_CALLER_WGPU_SURFACE_TOKEN_TAG);
}

fn ffi_resolve_caller_wgpu_resize(
    handle: *const flight_sdk::HostSurfaceResizeCapability,
) -> Option<flight_sdk::HostSurfaceResizeCapability> {
    return ffi_resolve_caller_wgpu_carrier(handle, FFI_CALLER_WGPU_RESIZE_TOKEN_TAG);
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Creates a Flight WGPU presentation owner from a caller-owned Linux or Android native window. descriptor and options are copied synchronously and accept their v1 struct_size or any larger value, ignoring trailing bytes. V1 accepts Xlib (nonzero Window; Display may be NULL; screen and visual_id copied), XCB (nonzero 32-bit window; connection may be NULL; screen and visual_id copied), Wayland (non-NULL wl_display and wl_surface), or Android (non-NULL ANativeWindow, all other payload fields zero). The caller must call on the platform window's owning thread and keep every referenced native object live on that same thread until successful suspension or destruction. Flight owns its WGPU instance, surface, adapter, device and queue; it never owns, pumps, resizes or destroys the native window. Rendering through Flight's surface API may present. On failure returns NULL and, when out_error is non-NULL, writes an owned diagnostic released with flight_free_string. On success writes NULL to out_error."]
#[doc = "flight-ffi ownership|owned-return|flight_free_caller_wgpu_context|FfiCallerWgpuContextHandle"]
#[doc = "flight-ffi nullable|out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_caller_wgpu_context(
    descriptor: *const FlightNativeWindowDescriptor,
    options: *const FlightCallerWgpuOptions,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiCallerWgpuContextHandle {
    unsafe { ffi_caller_wgpu_clear_error(out_error) };
    let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let descriptor = ffi_caller_wgpu_parse_descriptor(descriptor)?;
        let (width, height, preference) = ffi_caller_wgpu_parse_options(options)?;
        return ffi_create_caller_wgpu_owner(descriptor, width, height, preference);
    }));
    let owner = match created {
        Ok(Ok(owner)) => owner,
        Ok(Err(message)) => {
            unsafe { ffi_caller_wgpu_write_error(out_error, &message) };
            return std::ptr::null_mut();
        }
        Err(_) => {
            unsafe {
                ffi_caller_wgpu_write_error(
                    out_error,
                    "caller-WGPU context creation panicked",
                )
            };
            return std::ptr::null_mut();
        }
    };
    let pointer = Box::into_raw(owner);
    let Some(token) =
        ffi_tag_direct_handle(pointer, FFI_CALLER_WGPU_CONTEXT_TOKEN_TAG)
    else {
        unsafe { drop(Box::from_raw(pointer)) };
        unsafe {
            ffi_caller_wgpu_write_error(
                out_error,
                "caller-WGPU context alignment could not be tagged",
            )
        };
        return std::ptr::null_mut();
    };
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|On the creating thread, drop the presentation surface before releasing the native window. Keeps the device, queue and borrowed carriers live. Repeated suspension succeeds. Returns false for an invalid context, wrong thread or open frame. Finish and submit frames before suspension."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_suspend_caller_wgpu_surface(
    context: *mut FfiCallerWgpuContextHandle,
) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return ffi_caller_wgpu_with_context(context, false, |owner| {
            flight_host_wgpu_window::suspend_wgpu_window_host_surface(&owner.host)
        });
    })).unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|On the creating thread, bind a replacement native window to a suspended context using its existing device and render target. Supply positive physical dimensions and keep the descriptor's native objects alive until the next successful suspension or destruction. Returns false for invalid arguments, a still-bound context or an incompatible surface. A failed replacement leaves a suspended context available for retry."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_rebind_caller_wgpu_surface(
    context: *mut FfiCallerWgpuContextHandle,
    descriptor: *const FlightNativeWindowDescriptor,
    width: u32,
    height: u32,
) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return ffi_caller_wgpu_with_context(context, false, |owner| {
            let Ok(target) = ffi_caller_wgpu_parse_descriptor(descriptor)
                .and_then(ffi_caller_wgpu_surface_target) else {
                return false;
            };
            // SAFETY: the C caller lends the replacement until suspension or destruction.
            unsafe {
                flight_host_wgpu_window::rebind_wgpu_window_host_surface(
                    &owner.host, target, width, height,
                )
            }
        });
    })).unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Destroys a caller-WGPU owner on its creating thread without touching the caller's native window. Returns false for NULL, another handle family, a wrong-thread call, or while a presentation frame is open. After true, the context and every carrier borrowed from it are invalid C handles and must not be used again."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_caller_wgpu_context(
    context: *mut FfiCallerWgpuContextHandle,
) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(pointer) = ffi_caller_wgpu_context_pointer(context) else {
            return false;
        };
        let owner = unsafe { &*pointer };
        if flight_host_wgpu_window::has_wgpu_window_host_frame(&owner.host) {
            return false;
        }
        unsafe { drop(Box::from_raw(pointer)) };
        return true;
    }))
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Releases a caller-WGPU owner by calling flight_destroy_caller_wgpu_context. NULL is accepted. An open presentation frame keeps the owner live; end or discard it and call the checked destroy function."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_caller_wgpu_context(
    context: *mut FfiCallerWgpuContextHandle,
) {
    if !context.is_null() {
        let _ = unsafe { flight_destroy_caller_wgpu_context(context) };
    }
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Performs one nonblocking caller-driven WGPU poll on the creating thread, then polls Flight's queued device-loss tasks once. Starts no thread. Returns false for a refused context."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_caller_wgpu_context(
    context: *const FfiCallerWgpuContextHandle,
) -> bool {
    return ffi_caller_wgpu_with_context(context, false, |owner| {
        flight_host_wgpu_window::poll_wgpu_window_host(&owner.host)
    });
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Lends the caller-WGPU HostWgpuCapability on the creating thread. Its create/acquire/attach operations address only this context's one presentation surface. Returns NULL for a refused context."]
#[doc = "flight-ffi ownership|borrowed|the caller-WGPU context remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_caller_wgpu_capability(
    context: *const FfiCallerWgpuContextHandle,
) -> *const flight_sdk::HostWgpuCapability {
    return ffi_caller_wgpu_with_context(context, std::ptr::null(), |owner| {
        ffi_caller_wgpu_carrier_token(
            &owner.capability,
            FFI_CALLER_WGPU_CAPABILITY_TOKEN_TAG,
        )
    });
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Lends the caller-WGPU device/queue carrier on the creating thread. Returns NULL for a refused context."]
#[doc = "flight-ffi ownership|borrowed|the caller-WGPU context remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_caller_wgpu_device(
    context: *const FfiCallerWgpuContextHandle,
) -> *const flight_sdk::WgpuDevice {
    return ffi_caller_wgpu_with_context(context, std::ptr::null(), |owner| {
        ffi_caller_wgpu_carrier_token(
            &owner.device,
            FFI_CALLER_WGPU_DEVICE_TOKEN_TAG,
        )
    });
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Lends the canonical screen render target of a caller-WGPU context, built on first call with the context's own surface format and an alpha mode its surface offers (opaque when available), on the creating thread. Every later call on the live context returns the same target; pass it to flight_begin_wgpu_render_pass to draw and present to the caller's window. The context owns the target and releases it when destroyed. Returns NULL for a refused context or a surface that cannot present."]
#[doc = "flight-ffi ownership|borrowed|the caller-WGPU context remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_caller_wgpu_render_target(
    context: *const FfiCallerWgpuContextHandle,
) -> *const flight_sdk::WgpuRenderTarget {
    return ffi_caller_wgpu_with_context(context, std::ptr::null(), |owner| {
        flight_host_wgpu_window::get_wgpu_window_host_render_target(&owner.host)
            .map_or(std::ptr::null(), std::ptr::from_ref)
    });
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Lends the canonical Flight presentation surface on the creating thread. It identifies the caller's native window but never owns or mutates that window. Returns NULL for a refused context."]
#[doc = "flight-ffi ownership|borrowed|the caller-WGPU context remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_caller_wgpu_surface(
    context: *const FfiCallerWgpuContextHandle,
) -> *const flight_sdk::SurfaceRef {
    return ffi_caller_wgpu_with_context(context, std::ptr::null(), |owner| {
        ffi_caller_wgpu_carrier_token(
            &owner.surface,
            FFI_CALLER_WGPU_SURFACE_TOKEN_TAG,
        )
    });
}

#[doc = "flight-ffi section|FLIGHT_CALLER_WGPU"]
#[doc = "flight-ffi contract|Lends the caller-WGPU backing-store resize capability on the creating thread. flight_resize_surface reconfigures only Flight's WGPU presentation surface to the supplied nonzero physical size; it never resizes the caller's native window. Returns NULL for a refused context."]
#[doc = "flight-ffi ownership|borrowed|the caller-WGPU context remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_caller_wgpu_surface_resize_capability(
    context: *const FfiCallerWgpuContextHandle,
) -> *const flight_sdk::HostSurfaceResizeCapability {
    return ffi_caller_wgpu_with_context(context, std::ptr::null(), |owner| {
        ffi_caller_wgpu_carrier_token(
            &owner.resize,
            FFI_CALLER_WGPU_RESIZE_TOKEN_TAG,
        )
    });
}
