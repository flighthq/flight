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

struct FfiCallerWgpuProviderIdentity;
struct FfiCallerWgpuSurfaceIdentity;

struct FfiCallerWgpuSurfaceOwner {
    surface: std::sync::Mutex<Option<wgpu::Surface<'static>>>,
    frame_lease: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

struct FfiCallerWgpuCanvasContext {
    owner: std::sync::Weak<FfiCallerWgpuSurfaceOwner>,
    alpha_modes: Vec<wgpu::CompositeAlphaMode>,
    configuration: std::sync::Arc<std::sync::Mutex<wgpu::SurfaceConfiguration>>,
    alive: std::sync::Arc<std::sync::atomic::AtomicBool>,
    created_thread: std::thread::ThreadId,
    width: std::sync::Arc<std::sync::atomic::AtomicU32>,
    height: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

type FfiCallerWgpuTask =
    std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

struct FfiCallerWgpuState {
    created_thread: std::thread::ThreadId,
    alive: std::sync::Arc<std::sync::atomic::AtomicBool>,
    provider: flight_sdk::ProviderRef,
    surface_identity: std::sync::Arc<dyn std::any::Any + Send + Sync>,
    owner: std::sync::Weak<FfiCallerWgpuSurfaceOwner>,
    alpha_modes: Vec<wgpu::CompositeAlphaMode>,
    configuration: std::sync::Arc<std::sync::Mutex<wgpu::SurfaceConfiguration>>,
    native: flight_sdk::WgpuNativeDevice,
    device: flight_sdk::WgpuDevice,
    context: flight_sdk::WgpuSurfaceContext,
    surface: flight_sdk::SurfaceRef,
    format: wgpu::TextureFormat,
    width: std::sync::Arc<std::sync::atomic::AtomicU32>,
    height: std::sync::Arc<std::sync::atomic::AtomicU32>,
    tasks: std::sync::Arc<std::sync::Mutex<Vec<FfiCallerWgpuTask>>>,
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
    // The canonical render target, built on first request with the context's own format and an alpha
    // mode its surface offers, so a stock C caller can present without choosing either.
    render_target: std::cell::OnceCell<Box<flight_sdk::WgpuRenderTarget>>,
    state: std::sync::Arc<FfiCallerWgpuState>,
    surface_owner: std::sync::Arc<FfiCallerWgpuSurfaceOwner>,
    _adapter: wgpu::Adapter,
    _instance: wgpu::Instance,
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

impl flight_sdk::WgpuCanvasContext for FfiCallerWgpuCanvasContext {
    fn configure(&self, canvas: &flight_sdk::WgpuCanvasConfiguration) {
        let Some(owner) = ffi_caller_wgpu_canvas_owner(self) else {
            return;
        };
        let mut configuration = self.configuration.lock().unwrap();
        configuration.usage = canvas.usage;
        configuration.format = canvas.format;
        configuration.width = canvas.width.max(1);
        configuration.height = canvas.height.max(1);
        let alpha_mode = if self.alpha_modes.contains(&canvas.alpha_mode) {
            canvas.alpha_mode
        } else if self.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
            wgpu::CompositeAlphaMode::Opaque
        } else {
            return;
        };
        configuration.alpha_mode = alpha_mode;
        configuration.present_mode = wgpu::PresentMode::Fifo;
        configuration.desired_maximum_frame_latency = 2;
        configuration.view_formats.clear();
        configuration.color_space = wgpu::SurfaceColorSpace::Auto;
        self.width
            .store(configuration.width, std::sync::atomic::Ordering::Release);
        self.height
            .store(configuration.height, std::sync::atomic::Ordering::Release);
        if let Some(surface) = owner.surface.lock().unwrap().as_ref() {
            surface.configure(&canvas.device.device, &configuration);
        }
    }

    fn get_current_texture(
        &self,
    ) -> Result<flight_sdk::WgpuCanvasFrame, flight_sdk::WgpuCanvasFrameError> {
        let owner = ffi_caller_wgpu_canvas_owner(self)
            .ok_or(flight_sdk::WgpuCanvasFrameError::Lost)?;
        return flight_sdk::WgpuCanvasFrame::acquire_with_host_lease(
            owner.surface.lock().unwrap().as_ref().ok_or(flight_sdk::WgpuCanvasFrameError::Lost)?,
            &owner.frame_lease,
        );
    }

    fn present(
        &self,
        device: &flight_sdk::WgpuNativeDevice,
        frame: flight_sdk::WgpuCanvasFrame,
    ) {
        if ffi_caller_wgpu_canvas_owner(self).is_some() {
            flight_sdk::present_wgpu_native_surface_frame(device, frame);
        }
    }

    fn unconfigure(&self) {}
}

fn ffi_caller_wgpu_canvas_owner(
    context: &FfiCallerWgpuCanvasContext,
) -> Option<std::sync::Arc<FfiCallerWgpuSurfaceOwner>> {
    if context.created_thread != std::thread::current().id()
        || !context.alive.load(std::sync::atomic::Ordering::Acquire)
    {
        return None;
    }
    let owner = context.owner.upgrade()?;
    if owner.surface.lock().unwrap().is_none() {
        return None;
    }
    return Some(owner);
}

fn ffi_caller_wgpu_state_is_live(state: &FfiCallerWgpuState) -> bool {
    return state.created_thread == std::thread::current().id()
        && state.alive.load(std::sync::atomic::Ordering::Acquire)
        && state.owner.upgrade().is_some();
}

fn ffi_caller_wgpu_state_owns_surface(
    state: &FfiCallerWgpuState,
    surface: &flight_sdk::SurfaceRef,
) -> bool {
    return std::sync::Arc::ptr_eq(&state.surface, surface);
}

fn ffi_caller_wgpu_reconfigure(
    state: &FfiCallerWgpuState,
    width: u32,
    height: u32,
) -> bool {
    if !ffi_caller_wgpu_state_is_live(state) || width == 0 || height == 0 {
        return false;
    }
    let Some(owner) = state.owner.upgrade() else {
        return false;
    };
    let slot = owner.surface.lock().unwrap();
    let Some(surface) = slot.as_ref() else {
        return false;
    };
    let mut configuration = state.configuration.lock().unwrap();
    configuration.width = width;
    configuration.height = height;
    surface.configure(&state.native.device, &configuration);
    state
        .width
        .store(width, std::sync::atomic::Ordering::Release);
    state
        .height
        .store(height, std::sync::atomic::Ordering::Release);
    return true;
}

fn ffi_caller_wgpu_configure_alpha_mode(
    state: &FfiCallerWgpuState,
    alpha_mode: flight_sdk::GpuCanvasAlphaMode,
) -> bool {
    if !ffi_caller_wgpu_state_is_live(state) {
        return false;
    }
    let requested = match alpha_mode {
        flight_sdk::GpuCanvasAlphaMode::Opaque => wgpu::CompositeAlphaMode::Opaque,
        flight_sdk::GpuCanvasAlphaMode::Premultiplied => {
            wgpu::CompositeAlphaMode::PreMultiplied
        }
    };
    if !state.alpha_modes.contains(&requested) {
        return false;
    }
    let Some(owner) = state.owner.upgrade() else {
        return false;
    };
    let slot = owner.surface.lock().unwrap();
    let Some(surface) = slot.as_ref() else {
        return false;
    };
    let mut configuration = state.configuration.lock().unwrap();
    configuration.alpha_mode = requested;
    surface.configure(&state.native.device, &configuration);
    return true;
}

fn ffi_caller_wgpu_presentation_surface(
    state: &std::sync::Arc<FfiCallerWgpuState>,
) -> flight_sdk::WgpuPresentationSurface {
    let width = state.width.clone();
    let height = state.height.clone();
    return flight_sdk::WgpuPresentationSurface {
        width: std::sync::Arc::new(move || {
            width.load(std::sync::atomic::Ordering::Acquire) as f32
        }),
        height: std::sync::Arc::new(move || {
            height.load(std::sync::atomic::Ordering::Acquire) as f32
        }),
    };
}

fn ffi_caller_wgpu_poll(state: &FfiCallerWgpuState) -> bool {
    if !ffi_caller_wgpu_state_is_live(state) {
        return false;
    }
    let _ = state.native.device.poll(wgpu::PollType::Poll);
    let mut pending = {
        let mut tasks = state.tasks.lock().unwrap();
        std::mem::take(&mut *tasks)
    };
    let waker = futures::task::noop_waker();
    let mut context = std::task::Context::from_waker(&waker);
    pending.retain_mut(|task| {
        return std::future::Future::poll(task.as_mut(), &mut context).is_pending();
    });
    state.tasks.lock().unwrap().extend(pending);
    return true;
}

fn ffi_caller_wgpu_host_spawn(
    provider: flight_sdk::ProviderRef,
    tasks: std::sync::Arc<std::sync::Mutex<Vec<FfiCallerWgpuTask>>>,
) -> flight_sdk::HostSpawnCapability {
    return flight_sdk::HostSpawnCapability {
        provider,
        spawn: std::sync::Arc::new(move |future| {
            tasks.lock().unwrap().push(future);
        }),
    };
}

fn ffi_create_caller_wgpu_owner(
    descriptor: FfiCallerWgpuRawDescriptor,
    width: u32,
    height: u32,
    power_preference: wgpu::PowerPreference,
) -> Result<Box<FfiCallerWgpuContextOwner>, String> {
    let instance = wgpu::Instance::default();
    let target = ffi_caller_wgpu_surface_target(descriptor)?;
    // SAFETY: the caller promises that every raw display/window handle stays valid on this thread
    // until suspension or destruction. Both release the surface before returning success.
    let surface = unsafe { instance.create_surface_unsafe(target) }
        .map_err(|error| format!("caller-WGPU surface creation failed: {error}"))?;
    let adapter = futures::executor::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            ..wgpu::RequestAdapterOptions::default()
        },
    ))
    .map_err(|error| format!("caller-WGPU adapter selection failed: {error}"))?;
    let compression = wgpu::Features::TEXTURE_COMPRESSION_BC
        | wgpu::Features::TEXTURE_COMPRESSION_ETC2
        | wgpu::Features::TEXTURE_COMPRESSION_ASTC;
    let (device, queue) = futures::executor::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("flight-caller-wgpu-device"),
            required_features: adapter.features() & compression,
            required_limits: wgpu::Limits::downlevel_defaults()
                .using_resolution(adapter.limits()),
            ..wgpu::DeviceDescriptor::default()
        },
    ))
    .map_err(|error| format!("caller-WGPU device creation failed: {error}"))?;
    let mut configuration = surface
        .get_default_config(&adapter, width, height)
        .ok_or_else(|| {
            "the selected adapter has no caller-WGPU presentation configuration".to_string()
        })?;
    configuration.present_mode = wgpu::PresentMode::Fifo;
    let surface_capabilities = surface.get_capabilities(&adapter);
    if surface_capabilities
        .alpha_modes
        .contains(&wgpu::CompositeAlphaMode::Opaque)
    {
        configuration.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
    }
    if configuration.format.is_srgb()
        && let Some(format) = surface_capabilities
            .formats
            .iter()
            .copied()
            .find(|format| !format.is_srgb())
    {
        configuration.format = format;
    }
    surface.configure(&device, &configuration);

    let created_thread = std::thread::current().id();
    let alive = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let width_value = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(width));
    let height_value = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(height));
    let configuration = std::sync::Arc::new(std::sync::Mutex::new(configuration));
    let surface_owner = std::sync::Arc::new(FfiCallerWgpuSurfaceOwner {
        surface: std::sync::Mutex::new(Some(surface)),
        frame_lease: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    });
    let provider: flight_sdk::ProviderRef =
        std::sync::Arc::new(FfiCallerWgpuProviderIdentity);
    let surface_identity: std::sync::Arc<dyn std::any::Any + Send + Sync> =
        std::sync::Arc::new(FfiCallerWgpuSurfaceIdentity);
    let tasks = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let native = flight_sdk::create_wgpu_native_device(
        device,
        queue,
        ffi_caller_wgpu_host_spawn(provider.clone(), tasks.clone()),
    );
    let wgpu_device = flight_sdk::WgpuDevice {
        provider: provider.clone(),
        handle: std::sync::Arc::new(native.clone()),
    };
    let canvas: std::sync::Arc<dyn flight_sdk::WgpuCanvasContext> =
        std::sync::Arc::new(FfiCallerWgpuCanvasContext {
            owner: std::sync::Arc::downgrade(&surface_owner),
            alpha_modes: surface_capabilities.alpha_modes.clone(),
            configuration: configuration.clone(),
            alive: alive.clone(),
            created_thread,
            width: width_value.clone(),
            height: height_value.clone(),
        });
    let context = flight_sdk::create_wgpu_surface_context(provider.clone(), canvas);
    let native_surface = flight_sdk::NativeSurfaceHandle {
        provider: provider.clone(),
        handle: surface_identity.clone(),
    };
    let surface: flight_sdk::SurfaceRef =
        flight_sdk::allocate_surface::<flight_sdk::SurfaceBase>(Some(native_surface));
    let format = configuration.lock().unwrap().format;
    let state = std::sync::Arc::new(FfiCallerWgpuState {
        created_thread,
        alive,
        provider: provider.clone(),
        surface_identity,
        owner: std::sync::Arc::downgrade(&surface_owner),
        alpha_modes: surface_capabilities.alpha_modes,
        configuration,
        native,
        device: wgpu_device.clone(),
        context,
        surface: surface.clone(),
        format,
        width: width_value,
        height: height_value,
        tasks,
    });

    let create_state = state.clone();
    let acquire_state = state.clone();
    let attach_state = state.clone();
    let support_state = state.clone();
    let capability = flight_sdk::HostWgpuCapability {
        provider: provider.clone(),
        create: std::sync::Arc::new(move |_window, width, height| {
            let width = width.max(0.0) as u32;
            let height = height.max(0.0) as u32;
            if !ffi_caller_wgpu_reconfigure(&create_state, width, height) {
                return None;
            }
            return Some(flight_sdk::NativeSurfaceHandle {
                provider: create_state.provider.clone(),
                handle: create_state.surface_identity.clone(),
            });
        }),
        acquire: std::sync::Arc::new(move |surface, options| {
            let result = if !ffi_caller_wgpu_state_is_live(&acquire_state)
                || !ffi_caller_wgpu_state_owns_surface(&acquire_state, surface)
                || options.format.as_ref().is_some_and(|format| {
                    flight_sdk::get_wgpu_texture_format(format)
                        != Some(acquire_state.format)
                })
            {
                Err(flight_sdk::FlightError {
                    kind: flight_sdk::FlightErrorKind::NotSupportedError,
                    message:
                        "the surface or format does not belong to this caller-WGPU context"
                            .to_string(),
                })
            } else {
                let mut acquisition = flight_sdk::create_wgpu_host_acquisition();
                acquisition.context = acquire_state.context.clone();
                acquisition.device = acquire_state.device.clone();
                acquisition.format =
                    flight_sdk::get_wgpu_texture_format_name(acquire_state.format).to_string();
                acquisition.ownership = flight_sdk::WgpuHostAcquisitionOwnership::Flight;
                acquisition.surface =
                    ffi_caller_wgpu_presentation_surface(&acquire_state);
                Ok(acquisition)
            };
            let future: flight_sdk::WgpuProviderFuture<flight_sdk::WgpuHostAcquisition> =
                Box::pin(async move { result });
            return future;
        }),
        attach_surface: std::sync::Arc::new(move |surface, attachment| {
            if !ffi_caller_wgpu_state_is_live(&attach_state)
                || !ffi_caller_wgpu_state_owns_surface(&attach_state, surface)
                || !std::sync::Arc::ptr_eq(
                    &attachment.device.provider,
                    &attach_state.provider,
                )
                || !std::sync::Arc::ptr_eq(
                    &attachment.device.handle,
                    &attach_state.device.handle,
                )
                || flight_sdk::get_wgpu_texture_format(&attachment.format)
                    != Some(attach_state.format)
                || !ffi_caller_wgpu_configure_alpha_mode(
                    &attach_state,
                    attachment.alpha_mode,
                )
            {
                return None;
            }
            return Some(flight_sdk::WgpuSurfaceAttachResult {
                context: attach_state.context.clone(),
                surface: ffi_caller_wgpu_presentation_surface(&attach_state),
            });
        }),
        is_supported: std::sync::Arc::new(move || {
            ffi_caller_wgpu_state_is_live(&support_state)
        }),
        release: std::sync::Arc::new(|_acquisition| {}),
    };

    let resize_state = state.clone();
    let resize = flight_sdk::HostSurfaceResizeCapability {
        provider,
        resize: std::sync::Arc::new(move |surface, width, height| {
            if ffi_caller_wgpu_state_owns_surface(&resize_state, surface) {
                let _ = ffi_caller_wgpu_reconfigure(
                    &resize_state,
                    width.max(0.0) as u32,
                    height.max(0.0) as u32,
                );
            }
        }),
    };
    return Ok(Box::new(FfiCallerWgpuContextOwner {
        magic: FFI_CALLER_WGPU_MAGIC,
        created_thread,
        capability: ffi_caller_wgpu_carrier(created_thread, capability),
        device: ffi_caller_wgpu_carrier(created_thread, wgpu_device),
        surface: ffi_caller_wgpu_carrier(created_thread, surface),
        resize: ffi_caller_wgpu_carrier(created_thread, resize),
        render_target: std::cell::OnceCell::new(),
        state,
        surface_owner,
        _adapter: adapter,
        _instance: instance,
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
            if owner.surface_owner.frame_lease.load(std::sync::atomic::Ordering::Acquire) != 0 {
                return false;
            }
            drop(owner.surface_owner.surface.lock().unwrap().take());
            return true;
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
            if width == 0 || height == 0 || owner.surface_owner.surface.lock().unwrap().is_some() {
                return false;
            }
            let Ok(target) = ffi_caller_wgpu_parse_descriptor(descriptor)
                .and_then(ffi_caller_wgpu_surface_target) else {
                return false;
            };
            // SAFETY: the caller lends this window until successful suspension or destruction.
            let Ok(surface) = (unsafe { owner._instance.create_surface_unsafe(target) }) else {
                return false;
            };
            let caps = surface.get_capabilities(&owner._adapter);
            let state = &owner.state;
            let mut config = state.configuration.lock().unwrap().clone();
            if !caps.formats.contains(&config.format)
                || !caps.usages.contains(config.usage)
                || !caps.present_modes.contains(&config.present_mode)
                || !state.alpha_modes.iter().all(|mode| caps.alpha_modes.contains(mode))
            {
                return false;
            }
            config.width = width;
            config.height = height;
            surface.configure(&state.native.device, &config);
            *state.configuration.lock().unwrap() = config;
            state.width.store(width, std::sync::atomic::Ordering::Release);
            state.height.store(height, std::sync::atomic::Ordering::Release);
            *owner.surface_owner.surface.lock().unwrap() = Some(surface);
            return true;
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
        if owner
            .surface_owner
            .frame_lease
            .load(std::sync::atomic::Ordering::Acquire)
            != 0
        {
            return false;
        }
        owner
            .state
            .alive
            .store(false, std::sync::atomic::Ordering::Release);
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
        ffi_caller_wgpu_poll(&owner.state)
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
        if let Some(target) = owner.render_target.get() {
            return std::ptr::from_ref(target.as_ref());
        }
        let alpha_mode = if owner
            .state
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::Opaque)
        {
            flight_sdk::GpuCanvasAlphaMode::Opaque
        } else {
            flight_sdk::GpuCanvasAlphaMode::Premultiplied
        };
        let options = flight_sdk::WgpuScreenRenderTargetOptions {
            alpha_mode: Some(alpha_mode),
            color_space: None,
            format: Some(owner.state.format),
        };
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_sdk::create_wgpu_screen_render_target(
                &owner.capability.value,
                &owner.device.value,
                &owner.surface.value,
                Some(&options),
            )
        }));
        let Ok(screen) = built else {
            return std::ptr::null();
        };
        let target = owner.render_target.get_or_init(|| {
            Box::new(flight_sdk::WgpuRenderTarget::Screen(std::sync::Arc::new(
                std::sync::RwLock::new(screen),
            )))
        });
        return std::ptr::from_ref(target.as_ref());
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
