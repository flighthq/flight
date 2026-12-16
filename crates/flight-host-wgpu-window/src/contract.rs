//! Presentation and device capabilities for an externally managed native window.

use flight_entity::{FlightError, FlightErrorKind};
use flight_host::{HostSpawnCapability, NativeSurfaceHandle, ProviderRef, WgpuDevice, WgpuSurfaceContext};
use flight_render_wgpu::{
    WgpuCanvasConfiguration, WgpuCanvasContext, WgpuCanvasFrame, WgpuCanvasFrameError,
    WgpuNativeDevice, WgpuRenderTarget, WgpuScreenRenderTargetOptions,
    create_wgpu_native_device, create_wgpu_screen_render_target, create_wgpu_surface_context,
    get_wgpu_texture_format, get_wgpu_texture_format_name, present_wgpu_native_surface_frame,
};
use flight_surface::{
    GpuCanvasAlphaMode, HostSurfaceResizeCapability, HostWgpuCapability, SurfaceBase, SurfaceRef,
    WgpuHostAcquisition, WgpuHostAcquisitionOwnership, WgpuPresentationSurface, WgpuProviderFuture,
    WgpuSurfaceAttachResult, allocate_surface, create_wgpu_host_acquisition,
};

/// Creator-thread owner. Cloned capabilities stop working when this value drops.
pub struct WgpuWindowHost {
    capability: HostWgpuCapability,
    resize: HostSurfaceResizeCapability,
    render_target: std::cell::OnceCell<WgpuRenderTarget>,
    creator: std::marker::PhantomData<std::rc::Rc<()>>,
    state: std::sync::Arc<WindowState>,
    surface_owner: std::sync::Arc<WindowSurfaceOwner>,
    adapter: wgpu::Adapter,
    instance: wgpu::Instance,
}

impl Drop for WgpuWindowHost {
    fn drop(&mut self) {
        self.state.alive.store(false, std::sync::atomic::Ordering::Release);
    }
}

struct WindowProviderIdentity;
struct WindowSurfaceIdentity;

struct WindowSurfaceOwner {
    surface: std::sync::Mutex<Option<wgpu::Surface<'static>>>,
    frame_lease: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

struct WindowCanvasContext {
    owner: std::sync::Weak<WindowSurfaceOwner>,
    alpha_modes: Vec<wgpu::CompositeAlphaMode>,
    configuration: std::sync::Arc<std::sync::Mutex<wgpu::SurfaceConfiguration>>,
    alive: std::sync::Arc<std::sync::atomic::AtomicBool>,
    created_thread: std::thread::ThreadId,
    width: std::sync::Arc<std::sync::atomic::AtomicU32>,
    height: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

type WindowTask =
    std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

struct WindowState {
    created_thread: std::thread::ThreadId,
    alive: std::sync::Arc<std::sync::atomic::AtomicBool>,
    provider: ProviderRef,
    surface_identity: std::sync::Arc<dyn std::any::Any + Send + Sync>,
    owner: std::sync::Weak<WindowSurfaceOwner>,
    alpha_modes: Vec<wgpu::CompositeAlphaMode>,
    configuration: std::sync::Arc<std::sync::Mutex<wgpu::SurfaceConfiguration>>,
    native: WgpuNativeDevice,
    device: WgpuDevice,
    context: WgpuSurfaceContext,
    surface: SurfaceRef,
    format: wgpu::TextureFormat,
    width: std::sync::Arc<std::sync::atomic::AtomicU32>,
    height: std::sync::Arc<std::sync::atomic::AtomicU32>,
    tasks: std::sync::Arc<std::sync::Mutex<Vec<WindowTask>>>,
}

impl WgpuCanvasContext for WindowCanvasContext {
    fn configure(&self, canvas: &WgpuCanvasConfiguration) {
        let Some(owner) = canvas_owner(self) else {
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
    ) -> Result<WgpuCanvasFrame, WgpuCanvasFrameError> {
        let owner = canvas_owner(self)
            .ok_or(WgpuCanvasFrameError::Lost)?;
        return WgpuCanvasFrame::acquire_with_host_lease(
            owner.surface.lock().unwrap().as_ref().ok_or(WgpuCanvasFrameError::Lost)?,
            &owner.frame_lease,
        );
    }

    fn present(
        &self,
        device: &WgpuNativeDevice,
        frame: WgpuCanvasFrame,
    ) {
        if canvas_owner(self).is_some() {
            present_wgpu_native_surface_frame(device, frame);
        }
    }

    fn unconfigure(&self) {}
}

fn canvas_owner(
    context: &WindowCanvasContext,
) -> Option<std::sync::Arc<WindowSurfaceOwner>> {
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

fn state_is_live(state: &WindowState) -> bool {
    return state.created_thread == std::thread::current().id()
        && state.alive.load(std::sync::atomic::Ordering::Acquire)
        && state.owner.upgrade().is_some();
}

fn state_owns_surface(
    state: &WindowState,
    surface: &SurfaceRef,
) -> bool {
    return std::sync::Arc::ptr_eq(&state.surface, surface);
}

fn reconfigure(
    state: &WindowState,
    width: u32,
    height: u32,
) -> bool {
    if !state_is_live(state) || width == 0 || height == 0 {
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

fn configure_alpha_mode(
    state: &WindowState,
    alpha_mode: GpuCanvasAlphaMode,
) -> bool {
    if !state_is_live(state) {
        return false;
    }
    let requested = match alpha_mode {
        GpuCanvasAlphaMode::Opaque => wgpu::CompositeAlphaMode::Opaque,
        GpuCanvasAlphaMode::Premultiplied => {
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

fn presentation_surface(
    state: &std::sync::Arc<WindowState>,
) -> WgpuPresentationSurface {
    let width = state.width.clone();
    let height = state.height.clone();
    return WgpuPresentationSurface {
        width: std::sync::Arc::new(move || {
            width.load(std::sync::atomic::Ordering::Acquire) as f32
        }),
        height: std::sync::Arc::new(move || {
            height.load(std::sync::atomic::Ordering::Acquire) as f32
        }),
    };
}

fn poll(state: &WindowState) -> bool {
    if !state_is_live(state) {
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

fn host_spawn(
    provider: ProviderRef,
    tasks: std::sync::Arc<std::sync::Mutex<Vec<WindowTask>>>,
) -> HostSpawnCapability {
    return HostSpawnCapability {
        provider,
        spawn: std::sync::Arc::new(move |future| {
            tasks.lock().unwrap().push(future);
        }),
    };
}

/// Creates one presentation surface and selects a compatible adapter and device.
///
/// # Safety
/// Meet the safety requirements of the supplied wgpu surface target. Keep its native objects
/// valid on this thread until suspension succeeds or the host and all frames have dropped.
/// Finish all frames before dropping the host or reconfiguring its surface.
pub unsafe fn create_wgpu_window_host(
    target: wgpu::SurfaceTargetUnsafe,
    width: u32,
    height: u32,
    power_preference: wgpu::PowerPreference,
) -> Result<WgpuWindowHost, String> {
    if width == 0 || height == 0 {
        return Err("physical window dimensions must be positive".to_string());
    }
    let instance = wgpu::Instance::default();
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
    let surface_owner = std::sync::Arc::new(WindowSurfaceOwner {
        surface: std::sync::Mutex::new(Some(surface)),
        frame_lease: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    });
    let provider: ProviderRef =
        std::sync::Arc::new(WindowProviderIdentity);
    let surface_identity: std::sync::Arc<dyn std::any::Any + Send + Sync> =
        std::sync::Arc::new(WindowSurfaceIdentity);
    let tasks = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let native = create_wgpu_native_device(
        device,
        queue,
        host_spawn(provider.clone(), tasks.clone()),
    );
    let wgpu_device = WgpuDevice {
        provider: provider.clone(),
        handle: std::sync::Arc::new(native.clone()),
    };
    let canvas: std::sync::Arc<dyn WgpuCanvasContext> =
        std::sync::Arc::new(WindowCanvasContext {
            owner: std::sync::Arc::downgrade(&surface_owner),
            alpha_modes: surface_capabilities.alpha_modes.clone(),
            configuration: configuration.clone(),
            alive: alive.clone(),
            created_thread,
            width: width_value.clone(),
            height: height_value.clone(),
        });
    let context = create_wgpu_surface_context(provider.clone(), canvas);
    let native_surface = NativeSurfaceHandle {
        provider: provider.clone(),
        handle: surface_identity.clone(),
    };
    let surface: SurfaceRef =
        allocate_surface::<SurfaceBase>(Some(native_surface));
    let format = configuration.lock().unwrap().format;
    let state = std::sync::Arc::new(WindowState {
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
    let capability = HostWgpuCapability {
        provider: provider.clone(),
        create: std::sync::Arc::new(move |_window, width, height| {
            let width = width.max(0.0) as u32;
            let height = height.max(0.0) as u32;
            if !reconfigure(&create_state, width, height) {
                return None;
            }
            return Some(NativeSurfaceHandle {
                provider: create_state.provider.clone(),
                handle: create_state.surface_identity.clone(),
            });
        }),
        acquire: std::sync::Arc::new(move |surface, options| {
            let result = if !state_is_live(&acquire_state)
                || !state_owns_surface(&acquire_state, surface)
                || options.format.as_ref().is_some_and(|format| {
                    get_wgpu_texture_format(format)
                        != Some(acquire_state.format)
                })
            {
                Err(FlightError {
                    kind: FlightErrorKind::NotSupportedError,
                    message:
                        "the surface or format does not belong to this caller-WGPU context"
                            .to_string(),
                })
            } else {
                let mut acquisition = create_wgpu_host_acquisition();
                acquisition.context = acquire_state.context.clone();
                acquisition.device = acquire_state.device.clone();
                acquisition.format =
                    get_wgpu_texture_format_name(acquire_state.format).to_string();
                acquisition.ownership = WgpuHostAcquisitionOwnership::Flight;
                acquisition.surface =
                    presentation_surface(&acquire_state);
                Ok(acquisition)
            };
            let future: WgpuProviderFuture<WgpuHostAcquisition> =
                Box::pin(async move { result });
            return future;
        }),
        attach_surface: std::sync::Arc::new(move |surface, attachment| {
            if !state_is_live(&attach_state)
                || !state_owns_surface(&attach_state, surface)
                || !std::sync::Arc::ptr_eq(
                    &attachment.device.provider,
                    &attach_state.provider,
                )
                || !std::sync::Arc::ptr_eq(
                    &attachment.device.handle,
                    &attach_state.device.handle,
                )
                || get_wgpu_texture_format(&attachment.format)
                    != Some(attach_state.format)
                || !configure_alpha_mode(
                    &attach_state,
                    attachment.alpha_mode,
                )
            {
                return None;
            }
            return Some(WgpuSurfaceAttachResult {
                context: attach_state.context.clone(),
                surface: presentation_surface(&attach_state),
            });
        }),
        is_supported: std::sync::Arc::new(move || {
            state_is_live(&support_state)
        }),
        release: std::sync::Arc::new(|_acquisition| {}),
    };

    let resize_state = state.clone();
    let resize = HostSurfaceResizeCapability {
        provider,
        resize: std::sync::Arc::new(move |surface, width, height| {
            if state_owns_surface(&resize_state, surface) {
                let _ = reconfigure(
                    &resize_state,
                    width.max(0.0) as u32,
                    height.max(0.0) as u32,
                );
            }
        }),
    };
    return Ok(WgpuWindowHost {
        capability,
        resize,
        creator: std::marker::PhantomData,
        render_target: std::cell::OnceCell::new(),
        state,
        surface_owner,
        adapter,
        instance,
    });
}

/// Borrows the host's capability.
pub fn get_wgpu_window_host_capability(owner: &WgpuWindowHost) -> &HostWgpuCapability {
    return &owner.capability;
}

/// Borrows the host's device.
pub fn get_wgpu_window_host_device(owner: &WgpuWindowHost) -> &WgpuDevice {
    return &owner.state.device;
}

/// Borrows the host's surface.
pub fn get_wgpu_window_host_surface(owner: &WgpuWindowHost) -> &SurfaceRef {
    return &owner.state.surface;
}

/// Borrows the host's surface resize capability.
pub fn get_wgpu_window_host_surface_resize_capability(owner: &WgpuWindowHost) -> &HostSurfaceResizeCapability {
    return &owner.resize;
}

/// Polls the device and advances pending device-loss tasks without starting an event loop.
pub fn poll_wgpu_window_host(owner: &WgpuWindowHost) -> bool {
    return poll(&owner.state);
}

/// Reports whether a presentation frame still borrows the current native surface.
pub fn has_wgpu_window_host_frame(owner: &WgpuWindowHost) -> bool {
    return owner.surface_owner.frame_lease.load(std::sync::atomic::Ordering::Acquire) != 0;
}

/// Releases the window binding while retaining the device, capabilities and render target.
pub fn suspend_wgpu_window_host_surface(owner: &WgpuWindowHost) -> bool {
    if has_wgpu_window_host_frame(owner) {
        return false;
    }
    drop(owner.surface_owner.surface.lock().unwrap().take());
    return true;
}

/// Attaches a compatible replacement to a suspended host. Failure permits a retry.
///
/// # Safety
/// Uphold the same target and frame lifetime requirements as [create_wgpu_window_host].
pub unsafe fn rebind_wgpu_window_host_surface(
    owner: &WgpuWindowHost,
    target: wgpu::SurfaceTargetUnsafe,
    width: u32,
    height: u32,
) -> bool {
    if width == 0 || height == 0 || owner.surface_owner.surface.lock().unwrap().is_some() {
        return false;
    }
    // SAFETY: the caller lends this window until successful suspension or destruction.
    let Ok(surface) = (unsafe { owner.instance.create_surface_unsafe(target) }) else {
        return false;
    };
    let caps = surface.get_capabilities(&owner.adapter);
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
}

/// Lazily builds the canonical target with the device's format and a supported alpha mode.
pub fn get_wgpu_window_host_render_target(owner: &WgpuWindowHost) -> Option<&WgpuRenderTarget> {
    if let Some(target) = owner.render_target.get() {
        return Some(target);
    }
    if owner.surface_owner.surface.lock().unwrap().is_none() {
        return None;
    }
    let alpha_mode = if owner
        .state
        .alpha_modes
        .contains(&wgpu::CompositeAlphaMode::Opaque)
    {
        GpuCanvasAlphaMode::Opaque
    } else {
        GpuCanvasAlphaMode::Premultiplied
    };
    let options = WgpuScreenRenderTargetOptions {
        alpha_mode: Some(alpha_mode),
        color_space: None,
        format: Some(owner.state.format),
    };
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        create_wgpu_screen_render_target(
            &owner.capability,
            &owner.state.device,
            &owner.state.surface,
            Some(&options),
        )
    }));
    let screen = built.ok()?;
    return Some(owner.render_target.get_or_init(|| {
        WgpuRenderTarget::Screen(std::sync::Arc::new(std::sync::RwLock::new(screen)))
    }));
}
