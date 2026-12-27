//! Event-loop and capability implementation.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state, sugar-delegates) This native host owns winit and wgpu platform values, Flight's f64 geometry/clock boundary, its required monotonic clock, and ApplicationHandler trait plumbing

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use flight_app::{
    AppFrameCallback, AppProviderFuture, AppUnsubscribe, FullscreenTargetHandle,
    HostAppLocaleCapability, HostAppLoopCapability, HostAppPathCapability,
    HostElementFullscreenCapability, HostWindowAppearanceCapability, HostWindowAttentionCapability,
    HostWindowCapabilities, HostWindowFocusCapability, HostWindowFullscreenCapability,
    HostWindowGeometryCapability, HostWindowLifecycleCapability,
    HostWindowSizeConstraintsCapability, HostWindowStateCapability, HostWindowVisibilityCapability,
    HostWindowZOrderCapability, WindowBounds, WindowCloseRequestListener, WindowExposeListener,
    WindowMoveListener, WindowOptions, WindowResizeListener, WindowStateListener,
    WindowVisibilityListener,
};
use flight_bitmap::{Bitmap, create_bitmap};
use flight_dialog::HostMessageDialogCapability;
use flight_entity::{Ref, allocate_entity};
use flight_geometry::Vector2;
use flight_host::{
    FrameRequestHandle, HostSpawnCapability, InputIngressSource, NativeSurfaceHandle,
    NativeWindowHandle, ProviderRef, WgpuDevice,
};
use flight_input::{
    HostInputCapabilities, HostInputCursorPositionCapability, HostInputDropFileCapability,
    HostInputFocusCapability, HostInputIngressCapability, HostInputPointerLockCapability,
    HostInputTextInputCapability, InputIngressAttach, InputIngressRelease, InputIngressSink,
    InputPointerLockExitFuture, InputPointerLockExitOutcome, InputPointerLockExitReason,
    InputPointerLockRequestFuture, InputPointerLockRequestOutcome, InputPointerLockRequestReason,
    InputTargetHandle,
};
use flight_interaction::CursorBackend;
use flight_lifecycle::{
    AppLaunchKind, AppLifecycleState, HostLifecycleCapability, LifecycleListener,
    LifecycleUnsubscribe,
};
use flight_power::HostPowerCapabilities;
use flight_render_wgpu::{
    WgpuCanvasConfiguration, WgpuCanvasContext, WgpuCanvasFrame, WgpuCanvasFrameError,
    WgpuNativeDevice, create_wgpu_native_device, create_wgpu_surface_context,
    get_wgpu_requested_features, get_wgpu_requested_limits, get_wgpu_texture_format,
    get_wgpu_texture_format_name, present_wgpu_native_surface_frame,
};
use flight_screen::{
    HostScreenCapabilities, HostScreenDisplayModeCapability, HostScreenQueryCapability, ScreenInfo,
    ScreenMode, create_screen_info, create_screen_mode,
};
use flight_shell::{
    HostShellExternalCapability, ShellExternalFuture, ShellExternalOutcome, ShellExternalReason,
};
use flight_surface::{
    HostSurfaceCapabilities, HostSurfaceDisplayCapability, HostSurfaceResizeCapability,
    HostWgpuCapability, SurfaceBase, SurfaceRef, WgpuHostAcquisition, WgpuHostAcquisitionOptions,
    WgpuHostAcquisitionOwnership, WgpuPresentationSurface, WgpuProviderFuture,
    WgpuSurfaceAttachResult, WgpuSurfaceAttachment, allocate_surface, create_wgpu_host_acquisition,
    get_surface_handle,
};
use futures::executor::block_on;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{DeviceEvent, DeviceId, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use winit::window::{
    CursorGrabMode, Fullscreen, Icon, UserAttentionType, Window, WindowAttributes, WindowId,
    WindowLevel,
};

use crate::input_translation::should_dispatch_winit_key_event;
use crate::native_cursor::translate_winit_cursor;
use crate::native_locale::create_winit_app_locale_capability;
use crate::native_power::create_winit_power_capabilities;
use crate::{
    build_winit_ime_text_data, build_winit_keyboard_data, build_winit_pointer_data,
    build_winit_text_data, build_winit_touch_data, build_winit_wheel_data, dispatch_winit_text,
    get_winit_key_event_modifiers, is_winit_committed_key_text, is_winit_press,
    translate_winit_mouse_button, update_winit_pointer_buttons,
};

#[cfg(test)]
mod accept_confined_raw_motion_test;
mod desktop;
#[cfg(test)]
mod get_opaque_window_composite_alpha_mode_test;
#[cfg(test)]
mod monitor_refresh_rate_test;

/// Options applied when the host creates its one native window.
#[derive(Clone, Debug, PartialEq)]
pub struct WinitHostOptions {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub visible: bool,
    /// Whether the window opens with native chrome (title bar and border).
    pub frame: bool,
    /// Request a window with per-pixel alpha.
    pub transparent: bool,
    /// Which graphics adapter to prefer when several can present to the window. A preference is a
    /// hint: the platform still chooses, and the chosen adapter is reported by
    /// [`get_winit_host_adapter_name`] and [`get_winit_host_adapter_backend`].
    pub power_preference: WinitHostPowerPreference,
    pub render_backend: WinitHostRenderBackend,
}

/// Winit windows default to WGPU. None leaves the native window to a caller's presenter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WinitHostRenderBackend {
    #[default]
    Wgpu,
    None,
}

/// Which graphics adapter a winit host prefers when several can present to its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WinitHostPowerPreference {
    None = 0,
    LowPower = 1,
    HighPerformance = 2,
}

/// Structured host failure; [`explain_winit_host_failure`] supplies the user-facing diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WinitHostFailure {
    pub kind: WinitHostFailureKind,
    pub message: String,
}

struct InputAttachment {
    active: AtomicBool,
    sink: InputIngressSink,
}

#[derive(Default)]
struct InputAttachments {
    keyboard: Vec<Arc<InputAttachment>>,
    pointer: Vec<Arc<InputAttachment>>,
    relative_pointer: Vec<Arc<InputAttachment>>,
    text: Vec<Arc<InputAttachment>>,
    wheel: Vec<Arc<InputAttachment>>,
}

struct CloseSubscription {
    active: AtomicBool,
    close: Arc<dyn Fn() + Send + Sync>,
    request: WindowCloseRequestListener,
}

struct Listener<T: ?Sized> {
    active: AtomicBool,
    callback: Arc<T>,
}

struct WinitCursorBackend {
    state: Weak<ProviderState>,
}

// The presentation context reaches the surface and window only through the provider's liveness
// check, so acquisitions held past destroy never touch released native state.
struct WinitCanvasContext {
    state: Weak<ProviderState>,
}

struct GpuResources {
    _instance: wgpu::Instance,
    _adapter: wgpu::Adapter,
    transparent: bool,
    // Caller copies and presented capture both need COPY_SRC across surface reconfiguration.
    screen_copy_enabled: AtomicBool,
    usages: wgpu::TextureUsages,
    configuration: Mutex<wgpu::SurfaceConfiguration>,
    native: WgpuNativeDevice,
    device: WgpuDevice,
    context: flight_host::WgpuSurfaceContext,
    format: wgpu::TextureFormat,
}

// The copy of the last presented frame. Armed by `enable_winit_host_presented_frame_capture`, each
// present copies the swap-chain texture into `buffer` first; a read maps it, and while it is
// mapped the next present skips its copy instead of waiting.
#[derive(Default)]
struct PresentedFrameCapture {
    enabled: bool,
    map_pending: bool,
    buffer: Option<wgpu::Buffer>,
    width: u32,
    height: u32,
    bytes_per_row: u32,
    format: Option<wgpu::TextureFormat>,
}

struct ProviderIdentity;

struct WindowIdentity;

struct NativeGpu {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    transparent: bool,
    usages: wgpu::TextureUsages,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    configuration: wgpu::SurfaceConfiguration,
    format: wgpu::TextureFormat,
}

// The provider state outlives `destroy_winit_host` when capability clones are held, so it owns the
// native window and surface only through these slots, which `release_native` empties while the event
// loop can still flush the native destruction. Every capability reaches them through `window()` and
// `surface()` and fails closed once they are empty.
struct ProviderState {
    created_thread: ThreadId,
    provider: ProviderRef,
    window: RwLock<Option<Arc<Window>>>,
    window_id: WindowId,
    surface: RwLock<Option<Arc<wgpu::Surface<'static>>>>,
    source_handle: Arc<dyn Any + Send + Sync>,
    gpu: Option<GpuResources>,
    start: Instant,
    alive: AtomicBool,
    ime_allowed: AtomicBool,
    lifecycle: AtomicU32,
    exit_code: AtomicI32,
    physical_width: AtomicU32,
    physical_height: AtomicU32,
    next_frame_handle: AtomicI32,
    frame_callbacks: Mutex<BTreeMap<i32, AppFrameCallback>>,
    input: Mutex<InputAttachments>,
    modifiers: Mutex<ModifiersState>,
    pointer_position: Mutex<(f64, f64)>,
    pointer_buttons: AtomicU32,
    fullscreen: AtomicBool,
    // The cursor is shown only when the cursor backend has not hidden it and the pointer is not
    // locked; either owner restores visibility without overriding the other.
    cursor_hidden: AtomicBool,
    pointer_locked: AtomicBool,
    // Set while the lock is the X11 confine fallback, under which the X server delivers each raw
    // motion twice; `last_raw_motion` holds the first copy so its twin can be dropped.
    pointer_motion_doubled: AtomicBool,
    last_raw_motion: Mutex<Option<(f64, f64)>>,
    // Reported visibility is shown-and-not-occluded; `visible_reported` deduplicates notifications.
    #[cfg(target_os = "linux")]
    x11: Option<x11_window_state::X11WindowState>,
    shown: AtomicBool,
    occluded: AtomicBool,
    visible_reported: AtomicBool,
    // The last minimize/maximize state reported to state listeners.
    minimized: AtomicBool,
    maximized: AtomicBool,
    // Set while a redraw the host itself asked for is pending. A `RedrawRequested` that arrives
    // without one is the windowing system asking for the content again: an expose.
    host_redraw_pending: AtomicBool,
    // Touch devices in first-seen order; a device's index is its reported `device_id`.
    touch_devices: Mutex<Vec<DeviceId>>,
    close_listeners: Mutex<Vec<Arc<CloseSubscription>>>,
    fullscreen_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool) + Send + Sync>>>>,
    lifecycle_listeners: Mutex<Vec<Arc<Listener<dyn Fn() + Send + Sync>>>>,
    move_listeners: Mutex<Vec<Arc<Listener<dyn Fn(f32, f32) + Send + Sync>>>>,
    resize_listeners: Mutex<Vec<Arc<Listener<dyn Fn(f32, f32, f64) + Send + Sync>>>>,
    drop_file_listeners: Mutex<Vec<Arc<Listener<dyn Fn(&str) + Send + Sync>>>>,
    focus_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool) + Send + Sync>>>>,
    visibility_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool) + Send + Sync>>>>,
    expose_listeners: Mutex<Vec<Arc<Listener<dyn Fn() + Send + Sync>>>>,
    state_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool, bool) + Send + Sync>>>>,
    presented_capture: Mutex<PresentedFrameCapture>,
}

/// Owns the process's one winit event loop, shared by every window created on it. Windows hold the
/// shared state too, so the loop may be released before or after any of its windows; winit's loop
/// ends with the last of them.
pub struct WinitEventLoop {
    shared: Rc<WinitEventLoopShared>,
}

// winit allows one event loop per process. A window pump drains it through `WinitEventRouter`,
// which queues each window event for the window it names; lifecycle and device events name no
// window and reach every live window.
struct WinitEventLoopShared {
    exit: std::cell::Cell<Option<i32>>,
    wake: flight_host_platform_native::desktop::NativeWakeSource,
    created_thread: ThreadId,
    event_loop: RefCell<Option<EventLoop<()>>>,
    windows: RefCell<Vec<(WindowId, std::rc::Weak<RefCell<VecDeque<WinitQueuedEvent>>>)>>,
}

#[derive(Clone)]
enum WinitQueuedEvent {
    Device(DeviceEvent),
    Resumed,
    Suspended,
    Window(WindowEvent),
}

struct WinitEventRouter {
    woke: bool,
    windows: Vec<(WindowId, Rc<RefCell<VecDeque<WinitQueuedEvent>>>)>,
}

mod message_dialog;
#[cfg(target_os = "linux")]
mod x11_window_state;

struct WinitApplication {
    drops: desktop::FileDrops,
    theme_observer: flight_host_platform_native::desktop::ThemeObserver,
    state: Arc<ProviderState>,
    run_frame: Option<Box<dyn FnMut(f64) -> bool>>,
    frame_fired: bool,
}

/// Owns one window of a shared event loop and the capability records backed by that window.
pub struct WinitHost {
    #[cfg(target_os = "linux")]
    pointer_constraint: RefCell<flight_host_platform_native::desktop::PointerConstraint>,
    render_target: std::cell::OnceCell<flight_render_wgpu::WgpuRenderTarget>,
    offscreen: std::cell::OnceCell<WgpuDevice>,
    preference: WinitHostPowerPreference,
    adapter_backend: String,
    adapter_name: String,
    software_adapter: bool,
    event_loop: Rc<WinitEventLoopShared>,
    events: Rc<RefCell<VecDeque<WinitQueuedEvent>>>,
    application: WinitApplication,
    window_capabilities: HostWindowCapabilities,
    app_locale_capability: HostAppLocaleCapability,
    app_loop_capability: HostAppLoopCapability,
    app_path_capability: HostAppPathCapability,
    message_dialog: HostMessageDialogCapability,
    lifecycle_capability: HostLifecycleCapability,
    power_capabilities: HostPowerCapabilities,
    screen_capabilities: HostScreenCapabilities,
    shell_external_capability: HostShellExternalCapability,
    cursor_backend: Arc<dyn CursorBackend>,
    element_fullscreen_capability: HostElementFullscreenCapability,
    fullscreen_target: Ref<FullscreenTargetHandle>,
    input_ingress_capability: HostInputIngressCapability,
    input_capabilities: HostInputCapabilities,
    input_target: Ref<InputTargetHandle>,
    surface_capabilities: HostSurfaceCapabilities,
    wgpu_capability: HostWgpuCapability,
    input_source: InputIngressSource,
    native_window: NativeWindowHandle,
    surface: SurfaceRef,
}

/// The stage at which host creation or event-loop execution failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinitHostFailureKind {
    Adapter,
    Device,
    EventLoop,
    RunLoop,
    Surface,
    Thread,
    Window,
}

/// Result of one non-blocking event-loop pump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinitPumpStatus {
    Continue,
    Exit(i32),
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputAttachmentKind {
    Keyboard,
    Pointer,
    RelativePointer,
    Text,
    Wheel,
}

fn create_app_loop_capability(state: &Arc<ProviderState>) -> HostAppLoopCapability {
    let request_state = state.clone();
    let cancel_state = state.clone();
    let now_state = state.clone();
    return HostAppLoopCapability {
        provider: state.provider.clone(),
        now: Arc::new(move || now_state.now()),
        request_frame: Arc::new(move |callback| {
            let Some(window) = request_state.window() else {
                return FrameRequestHandle(0);
            };
            let handle = request_state
                .next_frame_handle
                .fetch_add(1, Ordering::AcqRel)
                .max(1);
            request_state
                .frame_callbacks
                .lock()
                .unwrap()
                .insert(handle, callback);
            request_state.request_host_redraw(&window);
            FrameRequestHandle(handle)
        }),
        cancel_frame: Arc::new(move |handle| {
            cancel_state
                .frame_callbacks
                .lock()
                .unwrap()
                .remove(&handle.0);
        }),
    };
}

fn create_element_fullscreen_capability(
    state: &Arc<ProviderState>,
    target: &Ref<FullscreenTargetHandle>,
) -> HostElementFullscreenCapability {
    let exit_state = state.clone();
    let request_state = state.clone();
    let window_target = target.clone();
    let subscribe_state = state.clone();
    return HostElementFullscreenCapability {
        provider: state.provider.clone(),
        exit: Arc::new(move || {
            let applied = exit_state.request_fullscreen(false);
            return Box::pin(async move { Ok(applied) }) as AppProviderFuture<bool>;
        }),
        request: Arc::new(move |target| {
            let applied =
                Arc::ptr_eq(target, &window_target) && request_state.request_fullscreen(true);
            return Box::pin(async move { Ok(applied) }) as AppProviderFuture<bool>;
        }),
        subscribe: Some(Arc::new(move |callback| {
            if !subscribe_state.is_live() {
                return Arc::new(|| {}) as AppUnsubscribe;
            }
            let (listener, release) = active_listener(callback);
            subscribe_state
                .fullscreen_listeners
                .lock()
                .unwrap()
                .push(listener);
            return release;
        })),
    };
}

fn create_gpu_resources(
    provider: ProviderRef,
    native: NativeGpu,
    state: Weak<ProviderState>,
) -> (GpuResources, Arc<wgpu::Surface<'static>>) {
    let mut native_device = create_wgpu_native_device(
        native.device,
        native.queue,
        create_host_spawn(provider.clone()),
    );
    native_device.downlevel = Some(native.adapter.get_downlevel_capabilities());
    let device = WgpuDevice {
        provider: provider.clone(),
        handle: Arc::new(native_device.clone()),
    };
    let canvas: Arc<dyn WgpuCanvasContext> = Arc::new(WinitCanvasContext { state });
    let context = create_wgpu_surface_context(provider, canvas);
    return (
        GpuResources {
            _instance: native.instance,
            _adapter: native.adapter,
            transparent: native.transparent,
            screen_copy_enabled: AtomicBool::new(false),
            usages: native.usages,
            configuration: Mutex::new(native.configuration),
            native: native_device,
            device,
            context,
            format: native.format,
        },
        Arc::new(native.surface),
    );
}

fn create_host_spawn(provider: ProviderRef) -> HostSpawnCapability {
    return HostSpawnCapability {
        provider,
        spawn: Arc::new(|future| {
            std::thread::spawn(move || block_on(future));
        }),
    };
}

// The window is the host's one input target. A subscription or lock request names it by borrowing
// its value, so it is matched by address; the closures hold a share of the target, which keeps that
// address fixed while the capability can be called. Any other target subscribes to nothing.
fn create_input_capabilities(
    state: &Arc<ProviderState>,
    target: &Ref<InputTargetHandle>,
    ingress: &HostInputIngressCapability,
) -> HostInputCapabilities {
    let target_address = {
        let value = target.read().unwrap();
        &*value as *const InputTargetHandle as usize
    };
    let is_window = {
        let target = target.clone();
        move |candidate: &InputTargetHandle| {
            let _held_target = &target;
            candidate as *const InputTargetHandle as usize == target_address
        }
    };
    let inert: InputIngressRelease = Arc::new(|| {});

    let drop_state = state.clone();
    let drop_is_window = is_window.clone();
    let drop_inert = inert.clone();
    let drop_file = HostInputDropFileCapability {
        provider: state.provider.clone(),
        subscribe: Arc::new(move |candidate, callback| {
            if !drop_is_window(candidate) || !drop_state.is_live() {
                return drop_inert.clone();
            }
            let (listener, release) = active_listener(callback);
            drop_state
                .drop_file_listeners
                .lock()
                .unwrap()
                .push(listener);
            return release;
        }),
    };

    let focus_state = state.clone();
    let focus_is_window = is_window.clone();
    let focus = HostInputFocusCapability {
        provider: state.provider.clone(),
        subscribe: Arc::new(move |candidate, focus_in, focus_out| {
            if !focus_is_window(candidate) || !focus_state.is_live() {
                return inert.clone();
            }
            let callback: Arc<dyn Fn(bool) + Send + Sync> =
                Arc::new(
                    move |focused| {
                        if focused { focus_in() } else { focus_out() }
                    },
                );
            let (listener, release) = active_listener(callback);
            focus_state.focus_listeners.lock().unwrap().push(listener);
            return release;
        }),
    };

    let request_state = state.clone();
    let exit_state = state.clone();
    let pointer_lock = HostInputPointerLockCapability {
        provider: state.provider.clone(),
        exit: Arc::new(move || -> InputPointerLockExitFuture {
            let reason = if !exit_state.is_live() {
                InputPointerLockExitReason::ApiUnavailable
            } else if exit_state.lock_pointer(false) {
                InputPointerLockExitReason::Ok
            } else {
                InputPointerLockExitReason::OperationFailed
            };
            return Box::pin(async move { InputPointerLockExitOutcome { reason } });
        }),
        request: Arc::new(
            move |candidate: &InputTargetHandle| -> InputPointerLockRequestFuture {
                let reason = if !is_window(candidate) {
                    InputPointerLockRequestReason::TargetNotFound
                } else if !request_state.is_live() {
                    InputPointerLockRequestReason::ApiUnavailable
                } else if request_state.lock_pointer(true) {
                    InputPointerLockRequestReason::Ok
                } else {
                    InputPointerLockRequestReason::OperationFailed
                };
                return Box::pin(async move { InputPointerLockRequestOutcome { reason } });
            },
        ),
    };

    // winit warps on X11, Windows and macOS. Wayland lets a client move the cursor only as a hint
    // while it is locked, so an unlocked request there reports false rather than the slot vanishing.
    let cursor_state = state.clone();
    let cursor_position = HostInputCursorPositionCapability {
        provider: state.provider.clone(),
        set_position: Arc::new(move |source, x, y| {
            if !Arc::ptr_eq(&source.handle, &cursor_state.source_handle)
                || !x.is_finite()
                || !y.is_finite()
            {
                return false;
            }
            let Some(window) = cursor_state.window() else {
                return false;
            };
            return window
                .set_cursor_position(LogicalPosition::new(x, y))
                .is_ok();
        }),
    };

    let candidate_state = state.clone();
    let text_input = HostInputTextInputCapability {
        provider: state.provider.clone(),
        set_candidate_rectangle: Arc::new(move |source, rectangle| {
            if !Arc::ptr_eq(&source.handle, &candidate_state.source_handle) {
                return false;
            }
            let Some(window) = candidate_state.window() else {
                return false;
            };
            window.set_ime_cursor_area(
                LogicalPosition::new(f64::from(rectangle.x), f64::from(rectangle.y)),
                LogicalSize::new(f64::from(rectangle.width), f64::from(rectangle.height)),
            );
            return true;
        }),
    };

    return HostInputCapabilities {
        cursor_position: Some(cursor_position),
        drop_file: Some(drop_file),
        focus: Some(focus),
        ingress: Some(ingress.clone()),
        pointer_lock: Some(pointer_lock),
        text_input: Some(text_input),
        ..HostInputCapabilities::default()
    };
}

fn create_input_ingress_capability(state: &Arc<ProviderState>) -> HostInputIngressCapability {
    return HostInputIngressCapability {
        provider: state.provider.clone(),
        attach_gamepad: unavailable_input(),
        attach_keyboard: attach_input(state.clone(), InputAttachmentKind::Keyboard),
        attach_pointer: attach_input(state.clone(), InputAttachmentKind::Pointer),
        attach_relative_pointer: attach_input(state.clone(), InputAttachmentKind::RelativePointer),
        attach_text: attach_input(state.clone(), InputAttachmentKind::Text),
        attach_wheel: attach_input(state.clone(), InputAttachmentKind::Wheel),
    };
}

fn create_lifecycle_capability(state: &Arc<ProviderState>) -> HostLifecycleCapability {
    let get_state = state.clone();
    let subscribe_state = state.clone();
    return HostLifecycleCapability {
        get_state: Arc::new(move || get_state.lifecycle()),
        subscribe: Arc::new(move |callback: LifecycleListener| {
            let listener = Arc::new(Listener {
                active: AtomicBool::new(true),
                callback,
            });
            subscribe_state
                .lifecycle_listeners
                .lock()
                .unwrap()
                .push(listener.clone());
            let release: LifecycleUnsubscribe = Arc::new(move || {
                listener.active.store(false, Ordering::Release);
            });
            release
        }),
        get_launch_kind: Some(Arc::new(|| AppLaunchKind::Cold)),
        subscribe_memory_warning: None,
    };
}

fn request_device(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
    power_preference: WinitHostPowerPreference,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), WinitHostFailure> {
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: match power_preference {
            WinitHostPowerPreference::None => wgpu::PowerPreference::None,
            WinitHostPowerPreference::LowPower => wgpu::PowerPreference::LowPower,
            WinitHostPowerPreference::HighPerformance => wgpu::PowerPreference::HighPerformance,
        },
        force_fallback_adapter: false,
        compatible_surface,
        ..wgpu::RequestAdapterOptions::default()
    }))
    .map_err(|error| failure(WinitHostFailureKind::Adapter, error))?;
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("flight-host-winit-device"),
        required_features: get_wgpu_requested_features(&adapter),
        required_limits: get_wgpu_requested_limits(
            &adapter,
            wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        ),
        ..wgpu::DeviceDescriptor::default()
    }))
    .map_err(|error| failure(WinitHostFailureKind::Device, error))?;
    Ok((adapter, device, queue))
}

impl WinitHost {
    /// Explicitly acquire a device for offscreen work, without creating a presentation surface.
    /// A window that already renders with WGPU reuses its device.
    pub fn request_offscreen_device(&self) -> Result<&WgpuDevice, WinitHostFailure> {
        require_creator_thread(self)?;
        if let Some(device) = get_winit_host_wgpu_device(self) {
            return Ok(device);
        }
        let (adapter, device, queue) =
            request_device(&wgpu::Instance::default(), None, self.preference)?;
        let provider = self.application.state.provider.clone();
        let mut native =
            create_wgpu_native_device(device, queue, create_host_spawn(provider.clone()));
        native.downlevel = Some(adapter.get_downlevel_capabilities());
        Ok(self.offscreen.get_or_init(|| WgpuDevice {
            provider,
            handle: Arc::new(native),
        }))
    }
}

fn create_native_gpu(
    window: Arc<Window>,
    power_preference: WinitHostPowerPreference,
    transparent: bool,
) -> Result<NativeGpu, WinitHostFailure> {
    let instance = wgpu::Instance::default();
    let surface = instance
        .create_surface(window.clone())
        .map_err(|error| failure(WinitHostFailureKind::Surface, error))?;
    let (adapter, device, queue) = request_device(&instance, Some(&surface), power_preference)?;
    let size = window.inner_size();
    let mut configuration = surface
        .get_default_config(&adapter, size.width.max(1), size.height.max(1))
        .ok_or_else(|| {
            failure(
                WinitHostFailureKind::Surface,
                "the selected adapter has no presentation configuration",
            )
        })?;
    // wgpu's default is the adapter's first mode, often Immediate or Mailbox. A resize reapplies this
    // configuration, so it has to keep the display sync the SDK's own attachment asks for.
    configuration.present_mode = wgpu::PresentMode::Fifo;
    let capabilities = surface.get_capabilities(&adapter);
    configuration.alpha_mode = window_alpha_mode(&capabilities.alpha_modes, transparent)
        .ok_or_else(|| {
            failure(
                WinitHostFailureKind::Surface,
                "no supported surface alpha mode",
            )
        })?;
    if configuration.format.is_srgb()
        && let Some(format) = capabilities
            .formats
            .iter()
            .copied()
            .find(|format| !format.is_srgb())
    {
        configuration.format = format;
    }
    surface.configure(&device, &configuration);
    let format = configuration.format;
    return Ok(NativeGpu {
        instance,
        adapter,
        transparent,
        usages: capabilities.usages,
        surface,
        device,
        queue,
        configuration,
        format,
    });
}

fn create_screen_capabilities(state: &Arc<ProviderState>) -> HostScreenCapabilities {
    let all_state = state.clone();
    let primary_state = state.clone();
    let cursor_state = state.clone();
    let query = HostScreenQueryCapability {
        provider: state.provider.clone(),
        destroy: None,
        get_screens: Arc::new(move |out| {
            *out = screens(&all_state);
        }),
        get_primary_screen: Arc::new(move |out| {
            *out = screens(&primary_state)
                .into_iter()
                .find(|screen| screen.is_primary)
                .unwrap_or_else(create_screen_info);
        }),
        get_cursor_position: Arc::new(move |out: &mut Vector2| {
            let (x, y) = *cursor_state.pointer_position.lock().unwrap();
            let outer = cursor_state
                .window()
                .map_or(LogicalPosition::new(0.0, 0.0), |window| {
                    window
                        .outer_position()
                        .unwrap_or_default()
                        .to_logical::<f64>(window.scale_factor())
                });
            out.x = outer.x + x;
            out.y = outer.y + y;
        }),
    };
    let modes_state = state.clone();
    let display_mode = HostScreenDisplayModeCapability {
        provider: state.provider.clone(),
        get_display_modes: Arc::new(move |screen_id, out: &mut Vec<ScreenMode>| {
            let Some(monitor) = modes_state.monitor(screen_id) else {
                return;
            };
            out.extend(
                monitor
                    .video_modes()
                    .map(|mode| video_mode_to_screen_mode(&mode)),
            );
        }),
    };
    return HostScreenCapabilities {
        display_mode: Some(display_mode),
        query: Some(query),
        ..HostScreenCapabilities::default()
    };
}

fn create_shell_external_capability(state: &Arc<ProviderState>) -> HostShellExternalCapability {
    let state = state.clone();
    return HostShellExternalCapability {
        open: Arc::new(move |url| {
            let reason = if state.created_thread == std::thread::current().id()
                && state.is_live()
                && open_external_url(&url)
            {
                ShellExternalReason::Ok
            } else {
                ShellExternalReason::OperationFailed
            };
            let future: ShellExternalFuture =
                Box::pin(async move { ShellExternalOutcome { reason } });
            return future;
        }),
    };
}

fn create_surface_capabilities(state: &Arc<ProviderState>) -> HostSurfaceCapabilities {
    let resize_state = state.clone();
    let display_state = state.clone();
    return HostSurfaceCapabilities {
        resize: Some(HostSurfaceResizeCapability {
            provider: state.provider.clone(),
            resize: Arc::new(move |surface, width, height| {
                if resize_state.is_our_surface(surface) {
                    resize_state.reconfigure_surface(width.max(0.0) as u32, height.max(0.0) as u32);
                }
            }),
        }),
        display: Some(HostSurfaceDisplayCapability {
            provider: state.provider.clone(),
            set_display_size: Arc::new(move |surface, width, height| {
                if !display_state.is_our_surface(surface) {
                    return;
                }
                display_state.request_inner_size(LogicalSize::new(
                    f64::from(width.max(1.0)),
                    f64::from(height.max(1.0)),
                ));
            }),
        }),
    };
}

fn create_wgpu_capability(state: &Arc<ProviderState>) -> HostWgpuCapability {
    let create_state = state.clone();
    let acquire_state = state.clone();
    let attach_state = state.clone();
    let support_state = state.clone();
    return HostWgpuCapability {
        provider: state.provider.clone(),
        create: Arc::new(move |_window, width, height| {
            if !create_state.is_live() || create_state.gpu.is_none() {
                return None;
            }
            create_state.reconfigure_surface(width.max(0.0) as u32, height.max(0.0) as u32);
            Some(NativeSurfaceHandle {
                provider: create_state.provider.clone(),
                handle: create_state.source_handle.clone(),
            })
        }),
        acquire: Arc::new(move |surface, options: &WgpuHostAcquisitionOptions| {
            let Some(gpu) = &acquire_state.gpu else {
                flight_host_platform_native::desktop::DesktopFeature::warn_no_presentation();
                return Box::pin(async {
                    Err(flight_entity::FlightError {
                        kind: flight_entity::FlightErrorKind::NotSupportedError,
                        message: "this winit window has no renderer".to_owned(),
                    })
                });
            };
            let result = if !acquire_state.is_live()
                || !acquire_state.is_our_surface(surface)
                || options
                    .format
                    .as_ref()
                    .is_some_and(|format| get_wgpu_texture_format(format) != Some(gpu.format))
            {
                Err(flight_entity::FlightError {
                    kind: flight_entity::FlightErrorKind::NotSupportedError,
                    message: "the surface or requested format does not belong to this winit host"
                        .to_string(),
                })
            } else {
                let mut acquisition = create_wgpu_host_acquisition();
                acquisition.context = gpu.context.clone();
                acquisition.device = gpu.device.clone();
                acquisition.format = get_wgpu_texture_format_name(gpu.format).to_string();
                acquisition.ownership = WgpuHostAcquisitionOwnership::Flight;
                acquisition.surface = live_presentation_surface(acquire_state.clone());
                Ok(acquisition)
            };
            let future: WgpuProviderFuture<WgpuHostAcquisition> = Box::pin(async move { result });
            future
        }),
        attach_surface: Arc::new(move |surface, attachment: &WgpuSurfaceAttachment| {
            let gpu = attach_state.gpu.as_ref()?;
            if !attach_state.is_live()
                || attach_state.created_thread != std::thread::current().id()
                || !attach_state.is_our_surface(surface)
                || !Arc::ptr_eq(&attachment.device.provider, &attach_state.provider)
                || !Arc::ptr_eq(&attachment.device.handle, &gpu.device.handle)
                || get_wgpu_texture_format(&attachment.format) != Some(gpu.format)
            {
                return None;
            }
            if !attach_state.configure_surface_alpha_mode() {
                return None;
            }
            Some(WgpuSurfaceAttachResult {
                context: gpu.context.clone(),
                surface: live_presentation_surface(attach_state.clone()),
            })
        }),
        is_supported: Arc::new(move || {
            support_state.gpu.is_some()
                && support_state.alive.load(Ordering::Acquire)
                && support_state.is_live()
        }),
        release: Arc::new(|_acquisition| {}),
    };
}

// Every window verb below resolves the live window through the provider and is a no-op once the
// host is destroyed. The host owns one window, so the `AppWindow` argument does not select a target.
fn create_window_capabilities(state: &Arc<ProviderState>) -> HostWindowCapabilities {
    let provider = state.provider.clone();
    let with_window = |state: &Arc<ProviderState>| {
        let state = state.clone();
        move |action: &dyn Fn(&Window)| {
            if let Some(window) = state.window() {
                action(&window);
            }
        }
    };

    let title = with_window(state);
    let frame_window = with_window(state);
    let appearance = HostWindowAppearanceCapability {
        provider: provider.clone(),
        set_frame: Some(Arc::new(move |_win, frame| {
            frame_window(&|window| window.set_decorations(frame));
        })),
        set_icon: None,
        set_icon_pixels: Some(Arc::new({
            let icon_window = with_window(state);
            move |_win, width, height, pixels: &[u8]| {
                // A size the platform cannot use leaves the current icon.
                let Ok(icon) = Icon::from_rgba(pixels.to_vec(), width, height) else {
                    return;
                };
                icon_window(&|window| window.set_window_icon(Some(icon.clone())));
            }
        })),
        #[cfg(target_os = "linux")]
        set_opacity: if state.x11.is_some() {
            let state = state.clone();
            Some(Arc::new(move |_win, opacity| {
                if let Some(_window) = state.window()
                    && let Some(observer) = &state.x11
                {
                    observer.set_opacity(opacity);
                }
            }))
        } else {
            None
        },
        #[cfg(not(target_os = "linux"))]
        set_opacity: None,
        set_title: Arc::new(move |_win, text| title(&|window| window.set_title(text))),
    };

    let focus_state = state.clone();
    let focus = HostWindowFocusCapability {
        is_focused: Some(Arc::new({
            let state = state.clone();
            move |_win| Some(state.window()?.has_focus())
        })),
        provider: provider.clone(),
        focus: Arc::new(move |_win| {
            let Some(window) = focus_state.window() else {
                return;
            };
            #[cfg(target_os = "linux")]
            if let Some(observer) = &focus_state.x11 {
                observer.request_focus();
                return;
            }
            window.focus_window();
        }),
    };

    let fullscreen_state = state.clone();
    let fullscreen = HostWindowFullscreenCapability {
        is_fullscreen: Some(Arc::new({
            let state = state.clone();
            move |_win| Some(state.window()?.fullscreen().is_some())
        })),
        provider: provider.clone(),
        set_exclusive_fullscreen: Some(Arc::new({
            let state = state.clone();
            move |_win, screen_id, mode: &ScreenMode| {
                state.request_exclusive_fullscreen(screen_id, mode)
            }
        })),
        set_fullscreen: Arc::new(move |_win, enabled| {
            fullscreen_state.request_fullscreen(enabled);
        }),
    };

    let center_window = with_window(state);
    let bounds_state = state.clone();
    let move_window = with_window(state);
    let resize_state = state.clone();
    let geometry = HostWindowGeometryCapability {
        get_screen_id: Some(Arc::new({
            let state = state.clone();
            move |_win| state.current_screen_id()
        })),
        provider: provider.clone(),
        center: Some(Arc::new(move |_win| {
            center_window(&|window| {
                let Some(monitor) = window.current_monitor() else {
                    return;
                };
                let monitor_position = monitor.position();
                let monitor_size = monitor.size();
                let size = window.outer_size();
                window.set_outer_position(PhysicalPosition::new(
                    monitor_position.x + (monitor_size.width.saturating_sub(size.width) / 2) as i32,
                    monitor_position.y
                        + (monitor_size.height.saturating_sub(size.height) / 2) as i32,
                ));
            });
        })),
        get_bounds: Arc::new(move |out: &mut WindowBounds, _win| {
            let Some(window) = bounds_state.window() else {
                return;
            };
            let scale = window.scale_factor();
            let position = window
                .outer_position()
                .unwrap_or_default()
                .to_logical::<f64>(scale);
            let size = window.inner_size().to_logical::<f64>(scale);
            out.x = position.x as f32;
            out.y = position.y as f32;
            out.width = size.width as f32;
            out.height = size.height as f32;
        }),
        set_position: Arc::new(move |_win, x, y| {
            move_window(&|window| {
                window.set_outer_position(LogicalPosition::new(f64::from(x), f64::from(y)));
            });
        }),
        set_size: Arc::new(move |_win, width, height| {
            resize_state.request_inner_size(LogicalSize::new(
                f64::from(width).max(1.0),
                f64::from(height).max(1.0),
            ));
        }),
        subscribe_move: Some(Arc::new({
            let state = state.clone();
            move |callback: WindowMoveListener| {
                let (listener, release) = active_listener(callback);
                state.move_listeners.lock().unwrap().push(listener);
                release
            }
        })),
        subscribe_resize: Some(Arc::new({
            let state = state.clone();
            move |_target, callback: WindowResizeListener| {
                let (listener, release) = active_listener(callback);
                state.resize_listeners.lock().unwrap().push(listener);
                release
            }
        })),
    };

    let close_state = state.clone();
    let open_state = state.clone();
    let lifecycle = HostWindowLifecycleCapability {
        provider: provider.clone(),
        close: Arc::new(move |_win| {
            close_state.alive.store(false, Ordering::Release);
            if let Some(window) = close_state.window() {
                window.set_visible(false);
            }
        }),
        open: Arc::new(move |win, options: &WindowOptions| {
            let Some(window) = open_state.window() else {
                return false;
            };
            let win = win.read().unwrap();
            window.set_title(&win.title);
            window.set_resizable(win.resizable);
            window.set_decorations(win.frame);
            // A position is promised only when the caller passed one; otherwise the platform
            // places the window. It is requested before the window is shown, because an X11
            // window manager places a window as it maps and would otherwise race the request.
            if options.x.is_some() || options.y.is_some() {
                window.set_outer_position(LogicalPosition::new(f64::from(win.x), f64::from(win.y)));
            }
            drop(window);
            open_state.set_shown(win.visible);
            let Some(window) = open_state.window() else {
                return false;
            };
            window.set_minimized(win.minimized);
            window.set_maximized(win.maximized);
            window.set_fullscreen(
                win.fullscreen
                    .then(|| Fullscreen::Borderless(window.current_monitor())),
            );
            open_state.refresh_fullscreen();
            open_state.request_inner_size(LogicalSize::new(
                f64::from(win.width.max(1.0)),
                f64::from(win.height.max(1.0)),
            ));
            true
        }),
        subscribe_close: Some(Arc::new({
            let state = state.clone();
            move |request, close| {
                let subscription = Arc::new(CloseSubscription {
                    active: AtomicBool::new(true),
                    close,
                    request,
                });
                state
                    .close_listeners
                    .lock()
                    .unwrap()
                    .push(subscription.clone());
                Arc::new(move || subscription.active.store(false, Ordering::Release))
            }
        })),
    };

    let max_window = with_window(state);
    let min_window = with_window(state);
    let resizable_window = with_window(state);
    let size_constraints = HostWindowSizeConstraintsCapability {
        provider: provider.clone(),
        set_maximum_size: Arc::new(move |_win, width, height| {
            max_window(&|window| {
                window.set_max_inner_size(Some(LogicalSize::new(
                    f64::from(width.max(1.0)),
                    f64::from(height.max(1.0)),
                )));
            });
        }),
        set_minimum_size: Arc::new(move |_win, width, height| {
            min_window(&|window| {
                window.set_min_inner_size(Some(LogicalSize::new(
                    f64::from(width.max(1.0)),
                    f64::from(height.max(1.0)),
                )));
            });
        }),
        set_resizable: Some(Arc::new(move |_win, value| {
            resizable_window(&|window| window.set_resizable(value));
        })),
    };

    let maximize_state = state.clone();
    let minimize_state = state.clone();
    let restore_state = state.clone();
    let window_state = HostWindowStateCapability {
        is_minimized: Some(Arc::new({
            let state = state.clone();
            move |_win| state.window_minimized(state.window()?.as_ref())
        })),
        is_maximized: Some(Arc::new({
            let state = state.clone();
            move |_win| Some(state.window()?.is_maximized())
        })),
        provider: provider.clone(),
        maximize: Arc::new(move |_win| {
            maximize_state.with_window_then_refresh_state(&|window| window.set_maximized(true));
        }),
        minimize: Arc::new(move |_win| {
            minimize_state.with_window_then_refresh_state(&|window| window.set_minimized(true));
        }),
        restore: Arc::new(move |_win| {
            restore_state.with_window_then_refresh_state(&|window| {
                window.set_minimized(false);
                window.set_maximized(false);
            });
        }),
        subscribe_state: Some(Arc::new({
            let state = state.clone();
            move |callback: WindowStateListener| {
                let (listener, release) = active_listener(callback);
                state.state_listeners.lock().unwrap().push(listener);
                release
            }
        })),
    };

    let attention_window = with_window(state);
    let attention = HostWindowAttentionCapability {
        provider: provider.clone(),
        flash_window_frame: None,
        request_attention: Arc::new(move |_win, attention| {
            attention_window(&|window| {
                window.request_user_attention(attention.then_some(UserAttentionType::Critical));
            });
        }),
    };

    let hide_state = state.clone();
    let show_state = state.clone();
    let visibility = HostWindowVisibilityCapability {
        provider: provider.clone(),
        hide: Arc::new(move |_win| hide_state.set_shown(false)),
        show: Arc::new(move |_win| show_state.set_shown(true)),
        subscribe_expose: Some(Arc::new({
            let state = state.clone();
            move |callback: WindowExposeListener| {
                let (listener, release) = active_listener(callback);
                state.expose_listeners.lock().unwrap().push(listener);
                release
            }
        })),
        subscribe_visibility: Some(Arc::new({
            let state = state.clone();
            move |callback: WindowVisibilityListener| {
                let (listener, release) = active_listener(callback);
                state.visibility_listeners.lock().unwrap().push(listener);
                release
            }
        })),
    };

    let level_window = with_window(state);
    let z_order = HostWindowZOrderCapability {
        provider,
        set_always_on_top: Arc::new(move |_win, value| {
            level_window(&|window| {
                window.set_window_level(if value {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                });
            });
        }),
    };

    return HostWindowCapabilities {
        appearance: Some(appearance),
        attention: Some(attention),
        focus: Some(focus),
        fullscreen: Some(fullscreen),
        geometry: Some(geometry),
        lifecycle: Some(lifecycle),
        size_constraints: Some(size_constraints),
        state: Some(window_state),
        visibility: Some(visibility),
        z_order: Some(z_order),
        ..HostWindowCapabilities::default()
    };
}

/// Creates one native window, event loop and wgpu surface/device pair.
/// Creates the process's one winit event loop on the calling thread. Windows created on it with
/// [`create_winit_event_loop_host`] share it, each receiving only its own window events. winit
/// refuses a second event loop for the life of the process.
pub fn create_winit_event_loop() -> Result<WinitEventLoop, WinitHostFailure> {
    let event_loop =
        EventLoop::new().map_err(|error| failure(WinitHostFailureKind::EventLoop, error))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let proxy = event_loop.create_proxy();
    let wake = flight_host_platform_native::desktop::NativeWakeSource::new(move || {
        proxy.send_event(()).is_ok()
    });
    return Ok(WinitEventLoop {
        shared: Rc::new(WinitEventLoopShared {
            exit: std::cell::Cell::new(None),
            wake,
            created_thread: std::thread::current().id(),
            event_loop: RefCell::new(Some(event_loop)),
            windows: RefCell::new(Vec::new()),
        }),
    });
}

/// Creates one window host on a shared winit event loop. The host pumps, renders and is destroyed
/// independently of the loop's other windows; a close request ends only this window.
pub fn create_winit_event_loop_host(
    event_loop: &WinitEventLoop,
    options: &WinitHostOptions,
) -> Result<WinitHost, WinitHostFailure> {
    if event_loop.shared.created_thread != std::thread::current().id() {
        return Err(failure(
            WinitHostFailureKind::Thread,
            "winit event-loop windows must be created on the loop's creating thread",
        ));
    }
    return create_winit_window_host(&event_loop.shared, options);
}

/// Creates a single-window winit host that owns a private event loop: exactly
/// [`create_winit_event_loop`] followed by one [`create_winit_event_loop_host`].
pub fn create_winit_host(options: &WinitHostOptions) -> Result<WinitHost, WinitHostFailure> {
    let event_loop = create_winit_event_loop()?;
    return create_winit_event_loop_host(&event_loop, options);
}

fn create_winit_window_host(
    shared: &Rc<WinitEventLoopShared>,
    options: &WinitHostOptions,
) -> Result<WinitHost, WinitHostFailure> {
    let attributes = window_attributes(options);
    let window = {
        let event_loop = shared.event_loop.borrow();
        let Some(event_loop) = event_loop.as_ref() else {
            return Err(failure(
                WinitHostFailureKind::RunLoop,
                "the winit event loop is running or was consumed",
            ));
        };
        #[allow(deprecated)]
        let window = event_loop
            .create_window(attributes)
            .map_err(|error| failure(WinitHostFailureKind::Window, error))?;
        Arc::new(window)
    };
    return create_host_for_window(shared, options, window);
}

fn window_attributes(options: &WinitHostOptions) -> WindowAttributes {
    return Window::default_attributes()
        .with_title(options.title.clone())
        .with_inner_size(LogicalSize::new(
            options.width.max(1.0),
            options.height.max(1.0),
        ))
        .with_transparent(options.transparent)
        .with_visible(options.visible)
        .with_decorations(options.frame);
}

fn create_host_for_window(
    shared: &Rc<WinitEventLoopShared>,
    options: &WinitHostOptions,
    window: Arc<Window>,
) -> Result<WinitHost, WinitHostFailure> {
    let provider: ProviderRef = Arc::new(ProviderIdentity);
    let power_capabilities = create_winit_power_capabilities(&provider, &window);
    // The source and native-window handles carry an identity token, never the window itself, so a
    // retained handle cannot keep the native window alive past destroy.
    let source_handle: Arc<dyn Any + Send + Sync> = Arc::new(WindowIdentity);
    let native_gpu = match options.render_backend {
        WinitHostRenderBackend::None => None,
        WinitHostRenderBackend::Wgpu => Some(create_native_gpu(
            window.clone(),
            options.power_preference,
            options.transparent,
        )?),
    };
    let adapter_info = native_gpu.as_ref().map(|gpu| gpu.adapter.get_info());
    let size = window.inner_size();
    let window_id = window.id();
    #[cfg(target_os = "linux")]
    let x11 = x11_window_state::observe_x11_window(&window);
    #[cfg(target_os = "linux")]
    if options.transparent
        && x11
            .as_ref()
            .is_some_and(|observer| !observer.has_alpha_visual())
    {
        return Err(failure(
            WinitHostFailureKind::Surface,
            "X11 did not provide a transparent visual",
        ));
    }
    let created_thread = std::thread::current().id();
    let state = Arc::new_cyclic(|weak: &Weak<ProviderState>| {
        let (gpu, surface) = native_gpu
            .map(|native| create_gpu_resources(provider.clone(), native, weak.clone()))
            .unzip();
        return ProviderState {
            created_thread,
            provider: provider.clone(),
            window: RwLock::new(Some(window)),
            window_id,
            surface: RwLock::new(surface),
            source_handle: source_handle.clone(),
            gpu,
            start: Instant::now(),
            alive: AtomicBool::new(true),
            ime_allowed: AtomicBool::new(false),
            lifecycle: AtomicU32::new(AppLifecycleState::Active as u32),
            exit_code: AtomicI32::new(0),
            physical_width: AtomicU32::new(size.width),
            physical_height: AtomicU32::new(size.height),
            next_frame_handle: AtomicI32::new(1),
            frame_callbacks: Mutex::new(BTreeMap::new()),
            input: Mutex::new(InputAttachments::default()),
            modifiers: Mutex::new(ModifiersState::empty()),
            pointer_position: Mutex::new((0.0, 0.0)),
            pointer_buttons: AtomicU32::new(0),
            fullscreen: AtomicBool::new(false),
            cursor_hidden: AtomicBool::new(false),
            pointer_locked: AtomicBool::new(false),
            pointer_motion_doubled: AtomicBool::new(false),
            last_raw_motion: Mutex::new(None),
            #[cfg(target_os = "linux")]
            x11,
            shown: AtomicBool::new(options.visible),
            occluded: AtomicBool::new(false),
            visible_reported: AtomicBool::new(options.visible),
            minimized: AtomicBool::new(false),
            host_redraw_pending: AtomicBool::new(false),
            maximized: AtomicBool::new(false),
            touch_devices: Mutex::new(Vec::new()),
            close_listeners: Mutex::new(Vec::new()),
            fullscreen_listeners: Mutex::new(Vec::new()),
            lifecycle_listeners: Mutex::new(Vec::new()),
            move_listeners: Mutex::new(Vec::new()),
            resize_listeners: Mutex::new(Vec::new()),
            drop_file_listeners: Mutex::new(Vec::new()),
            focus_listeners: Mutex::new(Vec::new()),
            visibility_listeners: Mutex::new(Vec::new()),
            expose_listeners: Mutex::new(Vec::new()),
            state_listeners: Mutex::new(Vec::new()),
            presented_capture: Mutex::new(PresentedFrameCapture::default()),
        };
    });

    let window_capabilities = create_window_capabilities(&state);
    let message_dialog = message_dialog::create_message_dialog(&state);
    let app_path_capability =
        flight_host_platform_native::create_native_app_path_capability(&provider);
    let app_locale_capability = create_winit_app_locale_capability(&provider);
    let app_loop_capability = create_app_loop_capability(&state);
    let lifecycle_capability = create_lifecycle_capability(&state);
    let screen_capabilities = create_screen_capabilities(&state);
    let shell_external_capability = create_shell_external_capability(&state);
    let cursor_backend: Arc<dyn CursorBackend> = Arc::new(WinitCursorBackend {
        state: Arc::downgrade(&state),
    });
    let fullscreen_target: Ref<FullscreenTargetHandle> = Arc::new(RwLock::new(allocate_entity()));
    let element_fullscreen_capability =
        create_element_fullscreen_capability(&state, &fullscreen_target);
    let input_ingress_capability = create_input_ingress_capability(&state);
    let input_target: Ref<InputTargetHandle> = Arc::new(RwLock::new(allocate_entity()));
    let input_capabilities =
        create_input_capabilities(&state, &input_target, &input_ingress_capability);
    let surface_capabilities = create_surface_capabilities(&state);
    let wgpu_capability = create_wgpu_capability(&state);
    let input_source = InputIngressSource {
        provider: provider.clone(),
        handle: source_handle.clone(),
    };
    let native_window = NativeWindowHandle {
        provider: provider.clone(),
        handle: source_handle.clone(),
    };
    let surface: SurfaceRef = allocate_surface::<SurfaceBase>(Some(NativeSurfaceHandle {
        provider,
        handle: source_handle,
    }));

    let events = Rc::new(RefCell::new(VecDeque::new()));
    shared
        .windows
        .borrow_mut()
        .push((window_id, Rc::downgrade(&events)));
    return Ok(WinitHost {
        #[cfg(target_os = "linux")]
        pointer_constraint: Default::default(),
        render_target: std::cell::OnceCell::new(),
        offscreen: std::cell::OnceCell::new(),
        preference: options.power_preference,
        adapter_backend: adapter_info
            .as_ref()
            .map(|info| info.backend.to_string())
            .unwrap_or_default(),
        software_adapter: adapter_info
            .as_ref()
            .is_some_and(|info| info.device_type == wgpu::DeviceType::Cpu),
        adapter_name: adapter_info.map(|info| info.name).unwrap_or_default(),
        event_loop: shared.clone(),
        events,
        application: WinitApplication {
            drops: Default::default(),
            theme_observer: Default::default(),
            state,
            run_frame: None,
            frame_fired: false,
        },
        window_capabilities,
        app_locale_capability,
        app_path_capability,
        message_dialog,
        app_loop_capability,
        lifecycle_capability,
        power_capabilities,
        screen_capabilities,
        shell_external_capability,
        cursor_backend,
        element_fullscreen_capability,
        fullscreen_target,
        input_ingress_capability,
        input_capabilities,
        input_target,
        surface_capabilities,
        wgpu_capability,
        input_source,
        native_window,
        surface,
    });
}

/// Constructs a native window using Flight's title when the caller omits it.
pub fn create_winit_window_options(
    title: Option<&str>,
    width: f64,
    height: f64,
    visible: bool,
) -> WinitHostOptions {
    return create_winit_host_options(title.unwrap_or("Flight"), width, height, visible);
}

/// Builds the plain options record consumed by [`create_winit_host`]. It prefers no adapter.
pub fn create_winit_host_options(
    title: &str,
    width: f64,
    height: f64,
    visible: bool,
) -> WinitHostOptions {
    return WinitHostOptions {
        title: title.to_string(),
        width,
        height,
        visible,
        frame: true,
        transparent: false,
        power_preference: WinitHostPowerPreference::None,
        render_backend: WinitHostRenderBackend::Wgpu,
    };
}

/// Returns an owned reference to the host's canonical window surface.
pub fn create_winit_host_surface(host: &WinitHost) -> SurfaceRef {
    return host.surface.clone();
}

// Whether a raw motion under the X11 confine grab is a fresh movement. Each raw motion arrives as an
// identical back-to-back pair: the first copy is kept and remembered, its twin is dropped and clears
// the memory, so a run of identical real movements still reports every one.
fn accept_confined_raw_motion(last: &mut Option<(f64, f64)>, delta: (f64, f64)) -> bool {
    if *last == Some(delta) {
        *last = None;
        return false;
    }
    *last = Some(delta);
    return true;
}

fn active_listener<T: ?Sized + Send + Sync + 'static>(
    callback: Arc<T>,
) -> (Arc<Listener<T>>, AppUnsubscribe) {
    let listener = Arc::new(Listener {
        active: AtomicBool::new(true),
        callback,
    });
    let release_listener = listener.clone();
    let release: AppUnsubscribe = Arc::new(move || {
        release_listener.active.store(false, Ordering::Release);
    });
    return (listener, release);
}

fn attach_input(state: Arc<ProviderState>, kind: InputAttachmentKind) -> InputIngressAttach {
    return Arc::new(move |source, sink, _options| {
        if !state.is_our_source(source) || !state.is_live() {
            return Arc::new(|| {});
        }
        let attachment = Arc::new(InputAttachment {
            active: AtomicBool::new(true),
            sink: sink.clone(),
        });
        state
            .input
            .lock()
            .unwrap()
            .list_mut(kind)
            .push(attachment.clone());
        if kind == InputAttachmentKind::Text {
            state.sync_ime_allowed();
        }
        let release_state = state.clone();
        return Arc::new(move || {
            if attachment.active.swap(false, Ordering::AcqRel) && kind == InputAttachmentKind::Text
            {
                release_state.sync_ime_allowed();
            }
        });
    });
}

/// Ends the host's lifetime on its creator thread and pumps pending native window destruction.
/// Capability clones fail closed immediately. An acquired frame keeps its surface and native
/// window alive until the frame is retired.
/// Releases the caller's hold on a shared winit event loop on its creating thread. Windows created on
/// it keep pumping; winit's loop ends when the loop and every one of its windows are gone, and no
/// further window can be created after this.
pub fn destroy_winit_event_loop(event_loop: WinitEventLoop) -> Result<(), WinitHostFailure> {
    if event_loop.shared.created_thread != std::thread::current().id() {
        return Err(failure(
            WinitHostFailureKind::Thread,
            "the winit event loop must be destroyed on its creating thread",
        ));
    }
    drop(event_loop);
    return Ok(());
}

pub fn destroy_winit_host(host: WinitHost) -> Result<(), WinitHostFailure> {
    require_creator_thread(&host)?;
    drop(host);
    return Ok(());
}

/// Arms readback of presented frames: from the next present on, each presented frame is also
/// copied for [`read_winit_host_presented_frame`]. The copy costs one texture-to-buffer transfer per
/// present, so it stays off until asked for.
pub fn enable_winit_host_presented_frame_capture(host: &WinitHost) {
    if enable_winit_host_screen_copy(host) {
        let state = &host.application.state;
        state.presented_capture.lock().unwrap().enabled = true;
    }
}

/// Enables caller-encoded copies from this window's screen target without arming presented-frame
/// capture. Call between frames, before acquiring the next surface texture. The request persists
/// across resizes and reconfiguration. Returns false if the live surface cannot support COPY_SRC.
pub fn enable_winit_host_screen_copy(host: &WinitHost) -> bool {
    let state = &host.application.state;
    let Some(gpu) = &state.gpu else {
        return false;
    };
    if state.created_thread != std::thread::current().id()
        || !gpu.usages.contains(wgpu::TextureUsages::COPY_SRC)
    {
        return false;
    }
    let Some(surface) = state.surface() else {
        return false;
    };
    let mut configuration = gpu.configuration.lock().unwrap();
    if !configuration.usage.contains(wgpu::TextureUsages::COPY_SRC) {
        configuration.usage |= wgpu::TextureUsages::COPY_SRC;
        surface.configure(&gpu.native.device, &configuration);
    }
    gpu.screen_copy_enabled.store(true, Ordering::Release);
    return true;
}

/// Produces a stable creation/run diagnostic without relying on ambient last-error state.
pub fn explain_winit_host_failure(failure: &WinitHostFailure) -> String {
    let stage = match failure.kind {
        WinitHostFailureKind::Adapter => "GPU adapter selection",
        WinitHostFailureKind::Device => "GPU device creation",
        WinitHostFailureKind::EventLoop => "winit event-loop creation",
        WinitHostFailureKind::RunLoop => "winit blocking event loop",
        WinitHostFailureKind::Surface => "wgpu presentation-surface creation",
        WinitHostFailureKind::Thread => "host thread contract",
        WinitHostFailureKind::Window => "native window creation",
    };
    return format!("flight-host-winit {stage} failed: {}", failure.message);
}

/// Explains why a pump did not remain live.
pub fn explain_winit_pump_status(status: WinitPumpStatus) -> &'static str {
    return match status {
        WinitPumpStatus::Continue => "the winit host is alive",
        WinitPumpStatus::Exit(_) => "the winit host event loop exited",
        WinitPumpStatus::Unavailable => {
            "pump mode is unavailable after the event loop has been consumed; use run_winit_host on platforms that require an OS-owned loop"
        }
    };
}

fn failure(kind: WinitHostFailureKind, message: impl ToString) -> WinitHostFailure {
    return WinitHostFailure {
        kind,
        message: message.to_string(),
    };
}

/// Borrows the frame scheduling capability.
// Select the native window alpha mode once. Canvas reconfiguration retains it.
fn window_alpha_mode(
    supported: &[wgpu::CompositeAlphaMode],
    transparent: bool,
) -> Option<wgpu::CompositeAlphaMode> {
    if transparent {
        use wgpu::CompositeAlphaMode::{Inherit, PostMultiplied, PreMultiplied};
        return [PreMultiplied, PostMultiplied, Inherit]
            .into_iter()
            .find(|mode| supported.contains(mode));
    }
    get_opaque_window_composite_alpha_mode(supported)
}

fn get_opaque_window_composite_alpha_mode(
    supported: &[wgpu::CompositeAlphaMode],
) -> Option<wgpu::CompositeAlphaMode> {
    for mode in [
        wgpu::CompositeAlphaMode::Opaque,
        wgpu::CompositeAlphaMode::Inherit,
        wgpu::CompositeAlphaMode::Auto,
    ] {
        if supported.contains(&mode) {
            return Some(mode);
        }
    }
    return supported.first().copied();
}

/// Borrows the preferred-locale capability captured from the native process environment.
/// The backend name of the adapter the host chose (`"vulkan"`, `"metal"`, `"dx12"`, `"gl"`).
pub fn get_winit_host_adapter_backend(host: &WinitHost) -> &str {
    return &host.adapter_backend;
}

/// The name the driver reports for the adapter the host chose.
pub fn get_winit_host_adapter_name(host: &WinitHost) -> &str {
    return &host.adapter_name;
}

pub fn get_winit_host_app_locale_capability(host: &WinitHost) -> &HostAppLocaleCapability {
    return &host.app_locale_capability;
}

pub fn get_winit_host_app_loop_capability(host: &WinitHost) -> &HostAppLoopCapability {
    return &host.app_loop_capability;
}

/// Borrows the executable, application and per-user directory snapshot.
pub fn get_winit_host_app_path_capability(host: &WinitHost) -> &HostAppPathCapability {
    return &host.app_path_capability;
}

/// Borrows the system-cursor backend used by an interaction manager for this window.
pub fn get_winit_host_cursor_backend(host: &WinitHost) -> &Arc<dyn CursorBackend> {
    return &host.cursor_backend;
}

/// Borrows the platform display handle of the host's native window, as raw-window-handle defines it.
/// The handle is a borrowed value: winit owns the window, the borrow cannot outlive the host, and it
/// is only valid on the host's creating thread. A call from another thread, or after the native
/// window is released, returns `HandleError::Unavailable`.
pub fn get_winit_host_display_handle(host: &WinitHost) -> Result<DisplayHandle<'_>, HandleError> {
    let state = &host.application.state;
    if state.created_thread != std::thread::current().id() {
        return Err(HandleError::Unavailable);
    }
    let window = state.window().ok_or(HandleError::Unavailable)?;
    let raw = window.display_handle()?.as_raw();
    // SAFETY: the host owns the window until `destroy_winit_host` consumes it, or until the blocking
    // run releases it while holding `&mut WinitHost`, so no `&WinitHost` borrow outlives the window.
    return Ok(unsafe { DisplayHandle::borrow_raw(raw) });
}

/// Borrows the element-fullscreen capability for the canonical host window target.
pub fn get_winit_host_element_fullscreen_capability(
    host: &WinitHost,
) -> &HostElementFullscreenCapability {
    return &host.element_fullscreen_capability;
}

/// Borrows the canonical fullscreen target representing this host window.
pub fn get_winit_host_fullscreen_target(host: &WinitHost) -> &Ref<FullscreenTargetHandle> {
    return &host.fullscreen_target;
}

/// Borrows the input capability group: ingress, file drop, focus and pointer lock on the window.
pub fn get_winit_host_input_capabilities(host: &WinitHost) -> &HostInputCapabilities {
    return &host.input_capabilities;
}

/// Borrows the cursor-position capability, which moves the cursor inside the host window.
pub fn get_winit_host_input_cursor_position_capability(
    host: &WinitHost,
) -> &HostInputCursorPositionCapability {
    return host.input_capabilities.cursor_position.as_ref().unwrap();
}

/// Borrows the file-drop capability; dropped paths arrive for [`get_winit_host_input_target`].
pub fn get_winit_host_input_drop_file_capability(host: &WinitHost) -> &HostInputDropFileCapability {
    return host.input_capabilities.drop_file.as_ref().unwrap();
}

/// Borrows the window focus capability for [`get_winit_host_input_target`].
pub fn get_winit_host_input_focus_capability(host: &WinitHost) -> &HostInputFocusCapability {
    return host.input_capabilities.focus.as_ref().unwrap();
}

/// Borrows keyboard, pointer, wheel and text ingress. Gamepad attachment is inert because winit has
/// no gamepad API.
pub fn get_winit_host_input_ingress_capability(host: &WinitHost) -> &HostInputIngressCapability {
    return &host.input_ingress_capability;
}

/// Borrows the pointer-lock capability for [`get_winit_host_input_target`].
pub fn get_winit_host_input_pointer_lock_capability(
    host: &WinitHost,
) -> &HostInputPointerLockCapability {
    return host.input_capabilities.pointer_lock.as_ref().unwrap();
}

/// Borrows the host-owned input source used with SDK attach functions.
pub fn get_winit_host_input_source(host: &WinitHost) -> &InputIngressSource {
    return &host.input_source;
}

/// Borrows the window's input target, the one target the drop, focus and pointer-lock capabilities
/// accept.
pub fn get_winit_host_input_target(host: &WinitHost) -> &Ref<InputTargetHandle> {
    return &host.input_target;
}

/// Borrows the text-input capability that places the IME candidate window for this host's input
/// source.
pub fn get_winit_host_input_text_input_capability(
    host: &WinitHost,
) -> &HostInputTextInputCapability {
    return host.input_capabilities.text_input.as_ref().unwrap();
}

/// Borrows the application lifecycle capability.
pub fn get_winit_host_lifecycle_capability(host: &WinitHost) -> &HostLifecycleCapability {
    return &host.lifecycle_capability;
}

/// Borrows the window's message and confirmation dialog provider.
pub fn get_winit_host_message_dialog(host: &WinitHost) -> &HostMessageDialogCapability {
    return &host.message_dialog;
}

/// Borrows the opaque native window handle.
pub fn get_winit_host_native_window(host: &WinitHost) -> &NativeWindowHandle {
    return &host.native_window;
}

/// Borrows the native power slots available for this window's platform and display server.
pub fn get_winit_host_power_capabilities(host: &WinitHost) -> &HostPowerCapabilities {
    return &host.power_capabilities;
}

/// Borrows the monitor/screen capability group.
pub fn get_winit_host_screen_capabilities(host: &WinitHost) -> &HostScreenCapabilities {
    return &host.screen_capabilities;
}

/// Borrows the display-mode capability that lists each monitor's video modes for exclusive
/// fullscreen.
pub fn get_winit_host_screen_display_mode_capability(
    host: &WinitHost,
) -> Option<&HostScreenDisplayModeCapability> {
    return host.screen_capabilities.display_mode.as_ref();
}

/// Borrows the filled monitor and cursor query capability.
pub fn get_winit_host_screen_query_capability(
    host: &WinitHost,
) -> Option<&HostScreenQueryCapability> {
    return host.screen_capabilities.query.as_ref();
}

/// Borrows the native external-URL capability.
pub fn get_winit_host_shell_external_capability(host: &WinitHost) -> &HostShellExternalCapability {
    return &host.shell_external_capability;
}

/// Returns the surface's configured composite alpha mode, including any platform fallback.
pub fn get_winit_host_surface_alpha_mode(host: &WinitHost) -> &str {
    use wgpu::CompositeAlphaMode;
    let Some(gpu) = &host.application.state.gpu else {
        return "none";
    };
    return match gpu.configuration.lock().unwrap().alpha_mode {
        CompositeAlphaMode::Opaque => "opaque",
        CompositeAlphaMode::Inherit => "inherit",
        CompositeAlphaMode::PreMultiplied => "premultiplied",
        CompositeAlphaMode::PostMultiplied => "postmultiplied",
        CompositeAlphaMode::Auto => "auto",
    };
}

/// Borrows logical/backing surface resize capabilities.
pub fn get_winit_host_surface_capabilities(host: &WinitHost) -> &HostSurfaceCapabilities {
    return &host.surface_capabilities;
}

/// Borrows the filled logical display-size capability.
pub fn get_winit_host_surface_display_capability(
    host: &WinitHost,
) -> Option<&HostSurfaceDisplayCapability> {
    return host.surface_capabilities.display.as_ref();
}

/// Borrows the filled backing-size reconfiguration capability.
pub fn get_winit_host_surface_resize_capability(
    host: &WinitHost,
) -> Option<&HostSurfaceResizeCapability> {
    return host.surface_capabilities.resize.as_ref();
}

/// Borrows this window's canonical screen target, configured for its presentation format.
/// An open pass retains the target and its acquired frame until submission, even if the host closes.
pub fn get_winit_host_render_target(
    host: &WinitHost,
) -> Option<&flight_render_wgpu::WgpuRenderTarget> {
    use flight_render_wgpu::{
        WgpuRenderTarget, WgpuScreenRenderTargetOptions, create_wgpu_screen_render_target,
    };
    require_creator_thread(host).ok()?;
    let capability = get_winit_host_wgpu_capability(host);
    let Some(gpu) = &host.application.state.gpu else {
        flight_host_platform_native::desktop::DesktopFeature::warn_no_presentation();
        return None;
    };
    let device = &gpu.device;
    let format = gpu.format;
    return Some(host.render_target.get_or_init(|| {
        let options = WgpuScreenRenderTargetOptions {
            format: Some(format),
            ..Default::default()
        };
        let screen =
            create_wgpu_screen_render_target(capability, device, &host.surface, Some(&options));
        WgpuRenderTarget::Screen(Arc::new(std::sync::RwLock::new(screen)))
    }));
}

/// Borrows the wgpu acquisition and presentation capability.
pub fn get_winit_host_wgpu_capability(host: &WinitHost) -> &HostWgpuCapability {
    return &host.wgpu_capability;
}

/// Borrows the host-owned device used by render states and screen render targets.
pub fn get_winit_host_wgpu_device(host: &WinitHost) -> Option<&WgpuDevice> {
    host.application
        .state
        .gpu
        .as_ref()
        .map(|gpu| &gpu.device)
        .or_else(|| host.offscreen.get())
}

/// Borrows the filled window appearance capability.
pub fn get_winit_host_window_appearance_capability(
    host: &WinitHost,
) -> Option<&HostWindowAppearanceCapability> {
    return host.window_capabilities.appearance.as_ref();
}

/// Borrows the filled window attention capability.
pub fn get_winit_host_window_attention_capability(
    host: &WinitHost,
) -> Option<&HostWindowAttentionCapability> {
    return host.window_capabilities.attention.as_ref();
}

/// Borrows the filled window capability group.
pub fn get_winit_host_window_capabilities(host: &WinitHost) -> &HostWindowCapabilities {
    return &host.window_capabilities;
}

/// Borrows the filled window focus capability.
pub fn get_winit_host_window_focus_capability(
    host: &WinitHost,
) -> Option<&HostWindowFocusCapability> {
    return host.window_capabilities.focus.as_ref();
}

/// Borrows the filled window fullscreen capability.
pub fn get_winit_host_window_fullscreen_capability(
    host: &WinitHost,
) -> Option<&HostWindowFullscreenCapability> {
    return host.window_capabilities.fullscreen.as_ref();
}

/// Borrows the filled window geometry capability.
pub fn get_winit_host_window_geometry_capability(
    host: &WinitHost,
) -> Option<&HostWindowGeometryCapability> {
    return host.window_capabilities.geometry.as_ref();
}

/// Borrows the platform window handle of the host's native window, as raw-window-handle defines it.
/// The handle is a borrowed value: winit owns the window, the borrow cannot outlive the host, and it
/// is only valid on the host's creating thread. A call from another thread, or after the native
/// window is released, returns `HandleError::Unavailable`.
pub fn get_winit_host_window_handle(host: &WinitHost) -> Result<WindowHandle<'_>, HandleError> {
    let state = &host.application.state;
    if state.created_thread != std::thread::current().id() {
        return Err(HandleError::Unavailable);
    }
    let window = state.window().ok_or(HandleError::Unavailable)?;
    let raw = window.window_handle()?.as_raw();
    // SAFETY: as for `get_winit_host_display_handle`: the window outlives every `&WinitHost` borrow.
    return Ok(unsafe { WindowHandle::borrow_raw(raw) });
}

/// Borrows the filled window lifecycle capability.
pub fn get_winit_host_window_lifecycle_capability(
    host: &WinitHost,
) -> Option<&HostWindowLifecycleCapability> {
    return host.window_capabilities.lifecycle.as_ref();
}

/// Borrows the filled window size-constraints capability.
pub fn get_winit_host_window_size_constraints_capability(
    host: &WinitHost,
) -> Option<&HostWindowSizeConstraintsCapability> {
    return host.window_capabilities.size_constraints.as_ref();
}

/// Borrows the filled window state capability.
pub fn get_winit_host_window_state_capability(
    host: &WinitHost,
) -> Option<&HostWindowStateCapability> {
    return host.window_capabilities.state.as_ref();
}

/// Borrows the filled window visibility capability.
pub fn get_winit_host_window_visibility_capability(
    host: &WinitHost,
) -> Option<&HostWindowVisibilityCapability> {
    return host.window_capabilities.visibility.as_ref();
}

/// Borrows the filled window z-order capability.
pub fn get_winit_host_window_z_order_capability(
    host: &WinitHost,
) -> Option<&HostWindowZOrderCapability> {
    return host.window_capabilities.z_order.as_ref();
}

/// Whether the host's adapter is a CPU (software) adapter, such as Mesa llvmpipe or WARP.
pub fn is_winit_host_software_adapter(host: &WinitHost) -> bool {
    return host.software_adapter;
}

// Whether the window lives on an X11 display, where a confined pointer reports raw motion twice.
fn is_x11_window(window: &Window) -> bool {
    return matches!(
        window.display_handle().map(|handle| handle.as_raw()),
        Ok(winit::raw_window_handle::RawDisplayHandle::Xlib(_)
            | winit::raw_window_handle::RawDisplayHandle::Xcb(_))
    );
}

fn live_presentation_surface(state: Arc<ProviderState>) -> WgpuPresentationSurface {
    let width_state = state.clone();
    return WgpuPresentationSurface {
        width: Arc::new(move || width_state.physical_width.load(Ordering::Acquire) as f32),
        height: Arc::new(move || state.physical_height.load(Ordering::Acquire) as f32),
    };
}

fn monitor_refresh_rate(millihertz: Option<u32>) -> f64 {
    return millihertz
        .filter(|rate| *rate > 0)
        .map_or(-1.0, |rate| f64::from(rate) / 1000.0);
}

fn monitor_to_screen(
    monitor: &winit::monitor::MonitorHandle,
    primary: bool,
    id: usize,
) -> ScreenInfo {
    let mut screen = create_screen_info();
    let scale = monitor.scale_factor();
    let position = monitor.position().to_logical::<f64>(scale);
    let physical = monitor.size();
    let logical = physical.to_logical::<f64>(scale);
    screen.id = id as f64 + 1.0;
    screen.x = position.x;
    screen.y = position.y;
    screen.width = logical.width;
    screen.height = logical.height;
    screen.work_width = logical.width;
    screen.work_height = logical.height;
    screen.scale_factor = scale;
    screen.is_primary = primary;
    screen.physical_width = f64::from(physical.width);
    screen.physical_height = f64::from(physical.height);
    screen.refresh_rate = monitor_refresh_rate(monitor.refresh_rate_millihertz());
    screen.label = monitor.name().unwrap_or_default();
    return screen;
}

fn open_external_url(url: &str) -> bool {
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("xdg-open").arg(url).status();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).status();
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("cmd")
        .args(["/D", "/S", "/C", "start", "", url])
        .status();
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = url;
        return false;
    }
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    return result.is_ok_and(|status| status.success());
}

/// Pumps pending OS events without taking ownership of the consumer's loop.
pub fn pump_winit_host(host: &mut WinitHost) -> Result<WinitPumpStatus, WinitHostFailure> {
    pump_winit_host_timeout(host, 0)
}

/// Wait up to timeout_ms for the first event, then dispatch the same turn as [`pump_winit_host`].
pub fn pump_winit_host_timeout(
    host: &mut WinitHost,
    timeout_ms: u32,
) -> Result<WinitPumpStatus, WinitHostFailure> {
    require_creator_thread(host)?;
    let timeout_ms = if host.application.state.alive.load(Ordering::Acquire) {
        timeout_ms
    } else {
        0
    };
    let Some((status, _)) = host.event_loop.pump_routed(timeout_ms) else {
        return Ok(WinitPumpStatus::Unavailable);
    };
    host.application.frame_fired = false;
    // Both copies of a confined raw motion arrive in one batch; an unmatched copy left from an
    // earlier batch must not swallow this batch's first fresh movement.
    *host.application.state.last_raw_motion.lock().unwrap() = None;
    loop {
        let Some(event) = host.events.borrow_mut().pop_front() else {
            break;
        };
        host.application.dispatch_queued(event);
    }
    #[cfg(target_os = "linux")]
    if let Some(observer) = &host.application.state.x11 {
        x11_window_state::refresh_x11_window(observer, &host.application.state);
    }
    if !host.application.frame_fired && host.application.state.alive.load(Ordering::Acquire) {
        host.application.fire_frame_point(None);
    }
    if let PumpStatus::Exit(code) = status {
        return Ok(WinitPumpStatus::Exit(code));
    }
    if host.application.state.alive.load(Ordering::Acquire) {
        return Ok(WinitPumpStatus::Continue);
    }
    return Ok(WinitPumpStatus::Exit(
        host.application.state.exit_code.load(Ordering::Acquire),
    ));
}

/// Reads back the last frame presented since [`enable_winit_host_presented_frame_capture`] as an
/// RGBA Bitmap, swizzled from a BGRA swap chain; pixels are as stored. Returns `None` when capture
/// is off, the surface does not accept COPY_SRC, nothing has been presented since, the map fails,
/// or it does not settle within `timeout_ms` (0 waits indefinitely).
pub fn read_winit_host_presented_frame(host: &WinitHost, timeout_ms: u32) -> Option<Bitmap> {
    let state = &host.application.state;
    let (buffer, width, height, bytes_per_row, format) = {
        let mut capture = state.presented_capture.lock().unwrap();
        let (Some(buffer), Some(format)) = (capture.buffer.clone(), capture.format) else {
            return None;
        };
        capture.map_pending = true;
        (
            buffer,
            capture.width,
            capture.height,
            capture.bytes_per_row,
            format,
        )
    };
    let settled: Arc<Mutex<Option<bool>>> = Arc::new(Mutex::new(None));
    let record = settled.clone();
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            *record.lock().unwrap() = Some(result.is_ok());
        });
    let _ = state
        .gpu
        .as_ref()?
        .native
        .device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: (timeout_ms != 0).then(|| Duration::from_millis(u64::from(timeout_ms))),
        });
    let mapped = settled.lock().unwrap().take() == Some(true);
    let bitmap = mapped.then(|| {
        let mut out = create_bitmap(width, height, None);
        let view = buffer
            .slice(..)
            .get_mapped_range()
            .expect("the presented-frame buffer is mapped for reading");
        let swizzle = matches!(
            format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        for y in 0..height as usize {
            let source_row = y * bytes_per_row as usize;
            let target_row = y * width as usize * 4;
            for x in 0..width as usize {
                let source = source_row + x * 4;
                let target = target_row + x * 4;
                out.data[target] = view[if swizzle { source + 2 } else { source }];
                out.data[target + 1] = view[source + 1];
                out.data[target + 2] = view[if swizzle { source } else { source + 2 }];
                out.data[target + 3] = view[source + 3];
            }
        }
        out
    });
    if mapped {
        buffer.unmap();
    }
    state.presented_capture.lock().unwrap().map_pending = false;
    return bitmap;
}

fn require_creator_thread(host: &WinitHost) -> Result<(), WinitHostFailure> {
    if host.application.state.created_thread != std::thread::current().id() {
        return Err(failure(
            WinitHostFailureKind::Thread,
            "create, pump, run and destroy must execute on the creating thread",
        ));
    }
    return Ok(());
}

/// Requests exit of one window without terminating its shared event loop.
pub fn request_winit_host_exit(host: &WinitHost) -> Result<(), WinitHostFailure> {
    require_creator_thread(host)?;
    host.application.state.alive.store(false, Ordering::Release);
    return Ok(());
}

/// Runs the OS-owned blocking loop for this host's window, calling `frame` at each host frame point
/// until it returns false or the window closes. The blocking loop consumes the shared event loop, so
/// its other windows stop pumping and no window can be created on it afterwards.
pub fn run_winit_host(
    host: &mut WinitHost,
    frame: impl FnMut(f64) -> bool + 'static,
) -> Result<(), WinitHostFailure> {
    require_creator_thread(host)?;
    let Some(event_loop) = host.event_loop.event_loop.borrow_mut().take() else {
        return Err(failure(
            WinitHostFailureKind::RunLoop,
            "the event loop was already consumed",
        ));
    };
    host.application.run_frame = Some(Box::new(frame));
    let result = event_loop.run_app(&mut host.application);
    host.event_loop.wake.close();
    host.application.run_frame = None;
    return result.map_err(|error| failure(WinitHostFailureKind::RunLoop, error));
}

fn screens(state: &ProviderState) -> Vec<ScreenInfo> {
    let Some(window) = state.window() else {
        return Vec::new();
    };
    let current = window.current_monitor();
    return window
        .available_monitors()
        .enumerate()
        .map(|(index, monitor)| {
            let primary = current.as_ref().is_some_and(|value| value == &monitor);
            monitor_to_screen(&monitor, primary, index)
        })
        .collect();
}

fn unavailable_input() -> InputIngressAttach {
    return Arc::new(|_source, _sink, _options| Arc::new(|| {}));
}

// Display modes are physical pixels, as the display is switched; refresh rates are reported in
// millihertz.
fn video_mode_to_screen_mode(mode: &winit::monitor::VideoModeHandle) -> ScreenMode {
    let mut out = create_screen_mode();
    let size = mode.size();
    out.width = f64::from(size.width);
    out.height = f64::from(size.height);
    out.refresh_rate = f64::from(mode.refresh_rate_millihertz()) / 1000.0;
    out.color_depth = f64::from(mode.bit_depth());
    return out;
}

impl Default for WinitHostOptions {
    fn default() -> Self {
        return Self {
            title: "Flight".to_string(),
            width: 800.0,
            height: 600.0,
            visible: true,
            frame: true,
            transparent: false,
            power_preference: WinitHostPowerPreference::None,
            render_backend: WinitHostRenderBackend::Wgpu,
        };
    }
}

impl fmt::Display for WinitHostFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(&explain_winit_host_failure(self));
    }
}

impl std::error::Error for WinitHostFailure {}

impl InputAttachments {
    fn has_active(&self, kind: InputAttachmentKind) -> bool {
        return self
            .list(kind)
            .iter()
            .any(|attachment| attachment.active.load(Ordering::Acquire));
    }

    fn list(&self, kind: InputAttachmentKind) -> Vec<Arc<InputAttachment>> {
        return match kind {
            InputAttachmentKind::Keyboard => self.keyboard.clone(),
            InputAttachmentKind::Pointer => self.pointer.clone(),
            InputAttachmentKind::RelativePointer => self.relative_pointer.clone(),
            InputAttachmentKind::Text => self.text.clone(),
            InputAttachmentKind::Wheel => self.wheel.clone(),
        };
    }

    fn list_mut(&mut self, kind: InputAttachmentKind) -> &mut Vec<Arc<InputAttachment>> {
        return match kind {
            InputAttachmentKind::Keyboard => &mut self.keyboard,
            InputAttachmentKind::Pointer => &mut self.pointer,
            InputAttachmentKind::RelativePointer => &mut self.relative_pointer,
            InputAttachmentKind::Text => &mut self.text,
            InputAttachmentKind::Wheel => &mut self.wheel,
        };
    }
}

impl WgpuCanvasContext for WinitCanvasContext {
    fn configure(&self, configuration: &WgpuCanvasConfiguration) {
        if let Some(state) = self.creator_thread_state() {
            state.configure_surface(configuration);
        }
    }

    // A zero live extent (minimized, or a zero backing size) and a released surface both skip the
    // frame: it draws into unpresented scratch storage.
    fn get_current_texture(&self) -> Result<WgpuCanvasFrame, WgpuCanvasFrameError> {
        let Some(state) = self.creator_thread_state() else {
            return Err(WgpuCanvasFrameError::Timeout);
        };
        if state.physical_width.load(Ordering::Acquire) == 0
            || state.physical_height.load(Ordering::Acquire) == 0
        {
            return Err(WgpuCanvasFrameError::Timeout);
        }
        let Some(surface) = state.surface() else {
            return Err(WgpuCanvasFrameError::Timeout);
        };
        return WgpuCanvasFrame::acquire_from_owned_surface(surface);
    }

    fn present(&self, device: &WgpuNativeDevice, frame: WgpuCanvasFrame) {
        let Some(state) = self.creator_thread_state() else {
            return;
        };
        let Some(window) = state.window() else {
            return;
        };
        state.copy_presented_frame(device, &frame.texture);
        window.pre_present_notify();
        present_wgpu_native_surface_frame(device, frame);
    }

    fn unconfigure(&self) {}
}

impl CursorBackend for WinitCursorBackend {
    fn set_cursor(&self, cursor: Option<&str>) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let Some(window) = state.window() else {
            return;
        };
        let translated = translate_winit_cursor(cursor);
        state
            .cursor_hidden
            .store(translated.is_none(), Ordering::Release);
        state.apply_cursor_visibility(&window);
        if let Some(icon) = translated {
            window.set_cursor(icon);
        }
    }
}

impl WinitCanvasContext {
    fn creator_thread_state(&self) -> Option<Arc<ProviderState>> {
        return self
            .state
            .upgrade()
            .filter(|state| state.created_thread == std::thread::current().id());
    }
}

impl ProviderState {
    // flight-lint: allow(f64) ScreenInfo.id is the one-based monitor index
    fn current_screen_id(&self) -> Option<f64> {
        let window = self.window()?;
        let current = window.current_monitor()?;
        let index = window
            .available_monitors()
            .position(|item| item == current)?;
        return Some(index as f64 + 1.0);
    }

    fn apply_cursor_visibility(&self, window: &Window) {
        let hidden = self.cursor_hidden.load(Ordering::Acquire)
            || self.pointer_locked.load(Ordering::Acquire);
        window.set_cursor_visible(!hidden);
    }

    fn configure_surface(&self, canvas: &WgpuCanvasConfiguration) -> bool {
        let (Some(surface), Some(gpu)) = (self.surface(), &self.gpu) else {
            return false;
        };
        let mut configuration = gpu.configuration.lock().unwrap();
        configuration.usage = canvas.usage & gpu.usages;
        if gpu.screen_copy_enabled.load(Ordering::Acquire) {
            configuration.usage |= gpu.usages & wgpu::TextureUsages::COPY_SRC;
        }
        configuration.format = canvas.format;
        configuration.width = canvas.width.max(1);
        configuration.height = canvas.height.max(1);
        configuration.present_mode = wgpu::PresentMode::Fifo;
        configuration.desired_maximum_frame_latency = 2;
        configuration.view_formats.clear();
        configuration.color_space = wgpu::SurfaceColorSpace::Auto;
        surface.configure(&canvas.device.device, &configuration);
        return true;
    }

    fn configure_surface_alpha_mode(&self) -> bool {
        let (Some(surface), Some(gpu)) = (self.surface(), &self.gpu) else {
            return false;
        };
        let configuration = gpu.configuration.lock().unwrap();
        surface.configure(&gpu.native.device, &configuration);
        return true;
    }

    fn copy_presented_frame(&self, device: &WgpuNativeDevice, texture: &wgpu::Texture) {
        let mut capture = self.presented_capture.lock().unwrap();
        if !capture.enabled
            || capture.map_pending
            || !texture.usage().contains(wgpu::TextureUsages::COPY_SRC)
        {
            return;
        }
        let width = texture.width();
        let height = texture.height();
        let bytes_per_row = (width * 4).div_ceil(256) * 256;
        if capture.buffer.is_none() || capture.width != width || capture.height != height {
            if let Some(buffer) = capture.buffer.take() {
                buffer.destroy();
            }
            capture.buffer = Some(device.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: u64::from(bytes_per_row) * u64::from(height),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }));
            capture.width = width;
            capture.height = height;
            capture.bytes_per_row = bytes_per_row;
        }
        let mut encoder = device
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: capture.buffer.as_ref().unwrap(),
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            texture.size(),
        );
        device.queue.submit([encoder.finish()]);
        capture.format = Some(texture.format());
    }

    fn fire_scheduled_frames(&self) {
        let callbacks = {
            let mut callbacks = self.frame_callbacks.lock().unwrap();
            std::mem::take(&mut *callbacks)
        };
        let now = self.now();
        for callback in callbacks.into_values() {
            callback(now);
        }
    }

    fn input_sinks(&self, kind: InputAttachmentKind) -> Vec<InputIngressSink> {
        return self
            .input
            .lock()
            .unwrap()
            .list(kind)
            .into_iter()
            .filter(|attachment| attachment.active.load(Ordering::Acquire))
            .map(|attachment| attachment.sink.clone())
            .filter(|sink| (sink.is_enabled)())
            .collect();
    }

    fn is_live(&self) -> bool {
        return self.window.read().unwrap().is_some();
    }

    fn is_our_source(&self, source: &InputIngressSource) -> bool {
        return Arc::ptr_eq(&self.provider, &source.provider)
            && Arc::ptr_eq(&self.source_handle, &source.handle);
    }

    fn is_our_surface(&self, surface: &SurfaceRef) -> bool {
        let borrowed = surface.read().unwrap();
        let Some(handle) = get_surface_handle(&*borrowed) else {
            return false;
        };
        return Arc::ptr_eq(&self.provider, &handle.provider)
            && Arc::ptr_eq(&self.source_handle, &handle.handle);
    }

    fn lifecycle(&self) -> AppLifecycleState {
        return match self.lifecycle.load(Ordering::Acquire) {
            value if value == AppLifecycleState::Active as u32 => AppLifecycleState::Active,
            value if value == AppLifecycleState::Inactive as u32 => AppLifecycleState::Inactive,
            _ => AppLifecycleState::Background,
        };
    }

    // Locked keeps the cursor in place and reports raw motion; a platform without it (X11, Windows)
    // confines the cursor to the window instead, which still streams the raw device deltas.
    fn lock_pointer(&self, locked: bool) -> bool {
        let Some(window) = self.window() else {
            return false;
        };
        let mut confined = false;
        let applied = if locked {
            window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| {
                    confined = true;
                    window.set_cursor_grab(CursorGrabMode::Confined)
                })
                .is_ok()
        } else {
            window.set_cursor_grab(CursorGrabMode::None).is_ok()
        };
        if applied {
            let doubled = locked && confined && is_x11_window(&window);
            self.pointer_motion_doubled
                .store(doubled, Ordering::Release);
            *self.last_raw_motion.lock().unwrap() = None;
            self.pointer_locked.store(locked, Ordering::Release);
            self.apply_cursor_visibility(&window);
        }
        return applied;
    }

    fn monitor(&self, screen_id: f64) -> Option<winit::monitor::MonitorHandle> {
        // Screen ids are 1-based positions in the window's monitor enumeration (`monitor_to_screen`).
        let index = screen_id - 1.0;
        if index < 0.0 || index.fract() != 0.0 {
            return None;
        }
        return self.window()?.available_monitors().nth(index as usize);
    }

    fn notify_drop_file(&self, path: &str) {
        let listeners = self.drop_file_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(path);
            }
        }
    }

    fn notify_expose(&self) {
        let listeners = self.expose_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)();
            }
        }
    }

    fn notify_focus(&self, focused: bool) {
        let listeners = self.focus_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(focused);
            }
        }
    }

    fn notify_resize(&self, size: PhysicalSize<u32>) {
        let Some(window) = self.window() else {
            return;
        };
        let scale = window.scale_factor();
        let logical = size.to_logical::<f64>(scale);
        let listeners = self.resize_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(logical.width as f32, logical.height as f32, scale);
            }
        }
    }

    fn now(&self) -> f64 {
        return self.start.elapsed().as_secs_f64() * 1_000.0;
    }

    fn reconfigure_surface(&self, width: u32, height: u32) {
        self.physical_width.store(width, Ordering::Release);
        self.physical_height.store(height, Ordering::Release);
        if width == 0 || height == 0 {
            return;
        }
        let (Some(surface), Some(gpu)) = (self.surface(), &self.gpu) else {
            return;
        };
        let mut configuration = gpu.configuration.lock().unwrap();
        configuration.width = width;
        configuration.height = height;
        surface.configure(&gpu.native.device, &configuration);
    }

    fn refresh_fullscreen(&self) {
        let fullscreen = self
            .window()
            .is_some_and(|window| window.fullscreen().is_some());
        self.set_fullscreen(fullscreen);
    }

    fn refresh_visibility(&self) {
        let visible = self.shown.load(Ordering::Acquire) && !self.occluded.load(Ordering::Acquire);
        if self.visible_reported.swap(visible, Ordering::AcqRel) == visible {
            return;
        }
        let listeners = self.visibility_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(visible);
            }
        }
    }

    fn window_minimized(&self, window: &Window) -> Option<bool> {
        #[cfg(target_os = "linux")]
        if let Some(observer) = &self.x11 {
            return observer.is_iconic();
        }
        return window.is_minimized();
    }

    fn refresh_window_state(&self) {
        // Focus and resize arrive on winit's connection. Let the X11 observer drain
        // mapping events before it publishes the corresponding WM_STATE changes.
        #[cfg(target_os = "linux")]
        if self.x11.is_some() {
            return;
        }
        if let Some(window) = self.window() {
            self.report_window_state(window.is_minimized().unwrap_or(false));
        }
    }

    fn report_window_state(&self, minimized: bool) {
        let Some(window) = self.window() else {
            return;
        };
        let maximized = window.is_maximized();
        let was_minimized = self.minimized.swap(minimized, Ordering::AcqRel);
        let was_maximized = self.maximized.swap(maximized, Ordering::AcqRel);
        if was_minimized == minimized && was_maximized == maximized {
            return;
        }
        let listeners = self.state_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(minimized, maximized);
            }
        }
    }

    // Revoke window and surface access. An outstanding frame owns its surface until retirement.
    fn release_native(&self) {
        self.alive.store(false, Ordering::Release);
        self.frame_callbacks.lock().unwrap().clear();
        drop(self.surface.write().unwrap().take());
        drop(self.window.write().unwrap().take());
    }

    fn request_exclusive_fullscreen(&self, screen_id: f64, mode: &ScreenMode) -> bool {
        let Some(window) = self.window() else {
            return false;
        };
        let Some(video_mode) = self.monitor(screen_id).and_then(|monitor| {
            monitor
                .video_modes()
                .find(|candidate| video_mode_to_screen_mode(candidate) == *mode)
        }) else {
            return false;
        };
        window.set_fullscreen(Some(Fullscreen::Exclusive(video_mode)));
        self.refresh_fullscreen();
        return true;
    }

    fn request_fullscreen(&self, enabled: bool) -> bool {
        let Some(window) = self.window() else {
            return false;
        };
        window.set_fullscreen(enabled.then(|| Fullscreen::Borderless(window.current_monitor())));
        self.refresh_fullscreen();
        return true;
    }

    // Wayland applies a requested size immediately, returns it, and may never send `Resized`, so the
    // returned size is applied here; platforms that resize asynchronously deliver `Resized` later.
    fn request_host_redraw(&self, window: &Window) {
        self.host_redraw_pending.store(true, Ordering::Release);
        window.request_redraw();
    }

    fn request_inner_size(&self, size: LogicalSize<f64>) {
        let Some(window) = self.window() else {
            return;
        };
        if let Some(applied) = window.request_inner_size(size) {
            self.resize_to(applied);
        }
    }

    fn resize_to(&self, size: PhysicalSize<u32>) {
        self.reconfigure_surface(size.width, size.height);
        self.notify_resize(size);
    }

    fn set_fullscreen(&self, fullscreen: bool) {
        if self.fullscreen.swap(fullscreen, Ordering::AcqRel) == fullscreen {
            return;
        }
        let listeners = self.fullscreen_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(fullscreen);
            }
        }
    }

    fn set_lifecycle(&self, state: AppLifecycleState) {
        let encoded = state as u32;
        if self.lifecycle.swap(encoded, Ordering::AcqRel) == encoded {
            return;
        }
        let listeners = self.lifecycle_listeners.lock().unwrap().clone();
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)();
            }
        }
    }

    fn set_shown(&self, shown: bool) {
        let Some(window) = self.window() else {
            return;
        };
        window.set_visible(shown);
        // The WM can acknowledge a rapid hide/show in separate pumps. Publish the
        // actual mapping transitions once, without first echoing both requests.
        #[cfg(target_os = "linux")]
        if let Some(observer) = &self.x11 {
            if !shown {
                observer.cancel_focus();
            }
            return;
        }
        self.shown.store(shown, Ordering::Release);
        self.refresh_visibility();
    }

    fn surface(&self) -> Option<Arc<wgpu::Surface<'static>>> {
        return self.surface.read().unwrap().clone();
    }

    // IME is allowed exactly while at least one text attachment is active.
    fn sync_ime_allowed(&self) {
        let wanted = self
            .input
            .lock()
            .unwrap()
            .has_active(InputAttachmentKind::Text);
        if self.ime_allowed.swap(wanted, Ordering::AcqRel) == wanted {
            return;
        }
        if let Some(window) = self.window() {
            window.set_ime_allowed(wanted);
        }
    }

    fn touch_device_id(&self, device: DeviceId) -> i32 {
        let mut devices = self.touch_devices.lock().unwrap();
        let index = devices
            .iter()
            .position(|known| *known == device)
            .unwrap_or_else(|| {
                devices.push(device);
                devices.len() - 1
            });
        return i32::try_from(index).unwrap_or(-1);
    }

    fn window(&self) -> Option<Arc<Window>> {
        return self.window.read().unwrap().clone();
    }

    fn with_window_then_refresh_state(&self, action: &dyn Fn(&Window)) {
        if let Some(window) = self.window() {
            action(&window);
        }
        self.refresh_window_state();
    }
}

impl WinitApplication {
    // A close ends only this window. The blocking run path also ends winit's loop, which it owns.
    fn dispatch_close_request(&self, event_loop: Option<&ActiveEventLoop>) {
        let listeners = self.state.close_listeners.lock().unwrap().clone();
        let vetoed = listeners
            .iter()
            .any(|listener| listener.active.load(Ordering::Acquire) && (listener.request)());
        if vetoed {
            return;
        }
        self.state.alive.store(false, Ordering::Release);
        for listener in listeners {
            if listener.active.load(Ordering::Acquire) {
                (listener.close)();
            }
        }
        if let Some(event_loop) = event_loop {
            event_loop.exit();
        }
    }

    fn dispatch_keyboard(&self, event: winit::event::KeyEvent) {
        let pressed = is_winit_press(event.state);
        let modifiers = get_winit_key_event_modifiers(
            *self.state.modifiers.lock().unwrap(),
            event.physical_key,
            pressed,
        );
        let data = build_winit_keyboard_data(
            &event.logical_key,
            event.physical_key,
            event.location,
            modifiers,
            event.repeat,
            self.state.now(),
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Keyboard) {
            if pressed {
                (sink.key_down)(&data);
            } else {
                (sink.key_up)(&data);
            }
        }
        if pressed
            && let Some(text) = event.text
            && is_winit_committed_key_text(&text, modifiers)
        {
            let text = build_winit_text_data(&text, false);
            for sink in self.state.input_sinks(InputAttachmentKind::Text) {
                dispatch_winit_text(&sink, &text);
            }
        }
    }

    fn dispatch_pointer_button(&self, button: winit::event::MouseButton, pressed: bool) {
        let button = translate_winit_mouse_button(button);
        let buttons = update_winit_pointer_buttons(
            self.state.pointer_buttons.load(Ordering::Acquire),
            button,
            pressed,
        );
        self.state.pointer_buttons.store(buttons, Ordering::Release);
        let (x, y) = *self.state.pointer_position.lock().unwrap();
        let mut data = build_winit_pointer_data(
            x,
            y,
            buttons,
            *self.state.modifiers.lock().unwrap(),
            self.state.now(),
        );
        data.button = button.button;
        data.pressure = if pressed { 0.5 } else { 0.0 };
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            if pressed {
                (sink.pointer_down)(&data);
            } else {
                (sink.pointer_up)(&data);
            }
        }
    }

    // winit reports an entry or exit without a position, so the crossing carries the last position
    // the host saw; winit follows an entry with a move carrying the position inside.
    fn dispatch_pointer_crossing(&self, entered: bool) {
        let (x, y) = *self.state.pointer_position.lock().unwrap();
        let data = build_winit_pointer_data(
            x,
            y,
            self.state.pointer_buttons.load(Ordering::Acquire),
            *self.state.modifiers.lock().unwrap(),
            self.state.now(),
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            if entered {
                (sink.pointer_enter)(&data);
            } else {
                (sink.pointer_leave)(&data);
            }
        }
    }

    fn dispatch_pointer_move(&self, position: PhysicalPosition<f64>) {
        let scale = self.scale_factor();
        let logical = position.to_logical::<f64>(scale);
        *self.state.pointer_position.lock().unwrap() = (logical.x, logical.y);
        let data = build_winit_pointer_data(
            logical.x,
            logical.y,
            self.state.pointer_buttons.load(Ordering::Acquire),
            *self.state.modifiers.lock().unwrap(),
            self.state.now(),
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            (sink.pointer_move)(&data);
        }
    }

    fn dispatch_queued(&mut self, event: WinitQueuedEvent) {
        match event {
            WinitQueuedEvent::Device(event) => self.handle_device_event(event),
            WinitQueuedEvent::Resumed => self.state.set_lifecycle(AppLifecycleState::Active),
            WinitQueuedEvent::Suspended => {
                self.state.set_lifecycle(AppLifecycleState::Background);
            }
            WinitQueuedEvent::Window(event) => self.handle_window_event(None, event),
        }
    }

    fn dispatch_touch(&self, touch: winit::event::Touch) {
        let mut data = build_winit_touch_data(
            &touch,
            *self.state.modifiers.lock().unwrap(),
            self.state.now(),
        );
        data.device_id = self.state.touch_device_id(touch.device_id);
        let logical = touch.location.to_logical::<f64>(self.scale_factor());
        data.x = logical.x;
        data.y = logical.y;
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            match touch.phase {
                TouchPhase::Started => (sink.pointer_down)(&data),
                TouchPhase::Moved => (sink.pointer_move)(&data),
                TouchPhase::Ended => (sink.pointer_up)(&data),
                TouchPhase::Cancelled => (sink.pointer_cancel)(&data),
            }
        }
    }

    fn dispatch_wheel(&self, delta: winit::event::MouseScrollDelta) {
        let (x, y) = *self.state.pointer_position.lock().unwrap();
        let data = build_winit_wheel_data(
            x,
            y,
            self.state.pointer_buttons.load(Ordering::Acquire),
            *self.state.modifiers.lock().unwrap(),
            &delta,
            self.state.now(),
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Wheel) {
            (sink.wheel)(&data);
        }
    }

    fn fire_frame_point(&mut self, event_loop: Option<&ActiveEventLoop>) {
        self.frame_fired = true;
        self.state.fire_scheduled_frames();
        let keep_running = self
            .run_frame
            .as_mut()
            .is_none_or(|callback| callback(self.state.now()));
        if !keep_running {
            self.state.alive.store(false, Ordering::Release);
            if let Some(event_loop) = event_loop {
                event_loop.exit();
            }
        }
    }
}

impl ApplicationHandler for WinitApplication {
    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "linux")]
        if let Some(observer) = &self.state.x11 {
            x11_window_state::refresh_x11_window(observer, &self.state);
        }
        *self.state.last_raw_motion.lock().unwrap() = None;
        if self.run_frame.is_some()
            && let Some(window) = self.state.window()
        {
            self.state.request_host_redraw(&window);
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        self.handle_device_event(event);
    }

    // The blocking loop is consumed when it exits, so the run path releases the window here, where
    // the loop can still flush its destruction; pump mode releases it in `destroy_winit_host`.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if self.run_frame.is_some() {
            self.state.release_native();
        }
    }

    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        self.state.set_lifecycle(AppLifecycleState::Active);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.state.set_lifecycle(AppLifecycleState::Background);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if window_id == self.state.window_id {
            self.handle_window_event(Some(event_loop), event);
        }
    }
}

impl WinitApplication {
    fn handle_device_event(&self, event: DeviceEvent) {
        // A pair's two copies are adjacent, so discrete input between them means the pairing broke:
        // forget the remembered copy rather than let it swallow a later fresh movement. Axis
        // motion is part of each raw motion's own delivery and leaves the pairing alone.
        if matches!(
            event,
            DeviceEvent::Button { .. } | DeviceEvent::Key(_) | DeviceEvent::MouseWheel { .. }
        ) {
            *self.state.last_raw_motion.lock().unwrap() = None;
        }
        if let DeviceEvent::MouseMotion { delta } = event {
            if self.state.pointer_motion_doubled.load(Ordering::Acquire)
                && !accept_confined_raw_motion(
                    &mut self.state.last_raw_motion.lock().unwrap(),
                    delta,
                )
            {
                return;
            }
            let mut data = build_winit_pointer_data(
                delta.0,
                delta.1,
                self.state.pointer_buttons.load(Ordering::Acquire),
                *self.state.modifiers.lock().unwrap(),
                self.state.now(),
            );
            data.delta_x = delta.0;
            data.delta_y = delta.1;
            for sink in self.state.input_sinks(InputAttachmentKind::RelativePointer) {
                (sink.pointer_move_relative)(&data);
            }
        }
    }

    // Pump mode dispatches queued events with no active loop; the blocking run path passes its own.
    fn handle_window_event(&mut self, event_loop: Option<&ActiveEventLoop>, event: WindowEvent) {
        match event {
            WindowEvent::ThemeChanged(value) => self.theme_observer.update(desktop::theme(value)),
            WindowEvent::CloseRequested => self.dispatch_close_request(event_loop),
            WindowEvent::Focused(focused) => {
                self.state.set_lifecycle(if focused {
                    AppLifecycleState::Active
                } else {
                    AppLifecycleState::Inactive
                });
                self.state.notify_focus(focused);
                self.state.refresh_window_state();
            }
            WindowEvent::DroppedFile(path) => {
                let path = path.to_string_lossy();
                self.drops.file(&path);
                self.state.notify_drop_file(&path);
            }
            WindowEvent::Occluded(occluded) => {
                // X11 visibility must be ordered with mapping and reparent notifications
                // on one connection. Winit's separate queue can deliver the cover first.
                #[cfg(target_os = "linux")]
                if self.state.x11.is_some() {
                    return;
                }
                self.state.occluded.store(occluded, Ordering::Release);
                self.state.refresh_visibility();
                self.state.refresh_window_state();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                if should_dispatch_winit_key_event(event.state, is_synthetic) {
                    self.dispatch_keyboard(event);
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                *self.state.modifiers.lock().unwrap() = modifiers.state();
            }
            WindowEvent::CursorMoved { position, .. } => self.dispatch_pointer_move(position),
            WindowEvent::CursorEntered { .. } => self.dispatch_pointer_crossing(true),
            WindowEvent::CursorLeft { .. } => self.dispatch_pointer_crossing(false),
            WindowEvent::MouseInput { state, button, .. } => {
                self.dispatch_pointer_button(button, is_winit_press(state));
            }
            WindowEvent::MouseWheel { delta, .. } => self.dispatch_wheel(delta),
            WindowEvent::Ime(ime) => {
                if let Some(data) = build_winit_ime_text_data(&ime) {
                    for sink in self.state.input_sinks(InputAttachmentKind::Text) {
                        dispatch_winit_text(&sink, &data);
                    }
                }
            }
            WindowEvent::Touch(touch) => self.dispatch_touch(touch),
            WindowEvent::Moved(position) => {
                let logical = position.to_logical::<f64>(self.scale_factor());
                let listeners = self.state.move_listeners.lock().unwrap().clone();
                for listener in listeners {
                    if listener.active.load(Ordering::Acquire) {
                        (listener.callback)(logical.x as f32, logical.y as f32);
                    }
                }
            }
            WindowEvent::Resized(size) => self.dispatch_resize(size),
            WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(window) = self.state.window() {
                    self.dispatch_resize(window.inner_size());
                }
            }
            WindowEvent::RedrawRequested => {
                // X11 delivers Expose on the same connection as MapNotify. Drain it before
                // drawing so the independent winit redraw queue cannot overtake a show.
                let requested = self.state.host_redraw_pending.swap(false, Ordering::AcqRel);
                #[cfg(target_os = "linux")]
                if let Some(observer) = &self.state.x11 {
                    x11_window_state::refresh_x11_window(observer, &self.state);
                } else if !requested {
                    self.state.notify_expose();
                }
                #[cfg(not(target_os = "linux"))]
                if !requested {
                    self.state.notify_expose();
                }
                self.fire_frame_point(event_loop);
            }
            _ => {}
        }
    }
}

impl WinitApplication {
    fn dispatch_resize(&self, size: PhysicalSize<u32>) {
        self.state.resize_to(size);
        self.state.refresh_fullscreen();
        self.state.refresh_window_state();
    }

    fn scale_factor(&self) -> f64 {
        return self
            .state
            .window()
            .map_or(1.0, |window| window.scale_factor());
    }
}

impl HasDisplayHandle for WinitHost {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        return get_winit_host_display_handle(self);
    }
}

impl HasWindowHandle for WinitHost {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        return get_winit_host_window_handle(self);
    }
}

impl Drop for WinitHost {
    // `WinitHost` is !Send, so this runs on the creator thread. Pump any native window destruction
    // queued when the host releases its references.
    fn drop(&mut self) {
        // A pass retains the target between encoding and submission without holding its lock.
        // Release only our reference so the last owner retires the textures and acquired frame.
        drop(self.render_target.take());
        if let Some(capability) = &self.power_capabilities.keep_awake
            && let Some(destroy) = &capability.destroy
        {
            destroy();
        }
        self.application.state.release_native();
        // Flushed events for the loop's other windows stay queued for their own pumps.
        for _ in 0..NATIVE_RELEASE_FLUSH_PUMPS {
            if self.event_loop.pump_routed(0).is_none() {
                return;
            }
        }
    }
}

impl ApplicationHandler for WinitEventRouter {
    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) {
        self.woke = true;
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        self.broadcast(&WinitQueuedEvent::Device(event));
    }

    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        self.broadcast(&WinitQueuedEvent::Resumed);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.broadcast(&WinitQueuedEvent::Suspended);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some((_, queue)) = self.windows.iter().find(|(id, _)| return *id == window_id) {
            queue
                .borrow_mut()
                .push_back(WinitQueuedEvent::Window(event));
        }
    }
}

impl WinitEventRouter {
    fn broadcast(&self, event: &WinitQueuedEvent) {
        for (_, queue) in &self.windows {
            queue.borrow_mut().push_back(event.clone());
        }
    }
}

impl WinitHost {
    /// Whether a pump can already deliver queued events or complete a requested exit.
    pub fn has_pending_events(&self) -> bool {
        !self.application.state.alive.load(Ordering::Acquire) || !self.events.borrow().is_empty()
    }
}

impl WinitEventLoop {
    /// Route OS events into window queues without firing frame or input callbacks.
    pub fn wait_for_events(&self, timeout_ms: u32) -> Option<bool> {
        self.shared.pump_routed(timeout_ms).map(|(_, ready)| ready)
    }
}

impl WinitEventLoopShared {
    // Drains winit's queue once and routes every event to the window queue it names. Returns `None`
    // while the loop is draining, running or consumed by a blocking run.
    fn pump_routed(&self, timeout_ms: u32) -> Option<(PumpStatus, bool)> {
        if let Some(code) = self.exit.get() {
            return Some((PumpStatus::Exit(code), true));
        }
        let mut event_loop = self.event_loop.try_borrow_mut().ok()?;
        let event_loop = event_loop.as_mut()?;
        let mut router = {
            let mut windows = self.windows.borrow_mut();
            windows.retain(|(_, queue)| return queue.strong_count() > 0);
            WinitEventRouter {
                woke: false,
                windows: windows
                    .iter()
                    .filter_map(|(id, queue)| return queue.upgrade().map(|queue| (*id, queue)))
                    .collect(),
            }
        };
        let wait = timeout_ms > 0
            && router
                .windows
                .iter()
                .all(|(_, queue)| queue.borrow().is_empty());
        if wait {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
        let timeout = if wait {
            Duration::from_millis(timeout_ms.into())
        } else {
            Duration::ZERO
        };
        let status = event_loop.pump_app_events(Some(timeout), &mut router);
        if wait {
            event_loop.set_control_flow(ControlFlow::Poll);
        }
        if let PumpStatus::Exit(code) = status {
            self.exit.set(Some(code));
        }
        let ready = self.exit.get().is_some()
            || router.woke
            || router
                .windows
                .iter()
                .any(|(_, queue)| !queue.borrow().is_empty());
        return Some((status, ready));
    }
}

const NATIVE_RELEASE_FLUSH_PUMPS: usize = 2;

#[cfg(target_os = "android")]
pub mod android;

#[cfg(any(target_os = "android", test))]
mod android_capabilities;

/// Whether the live window was configured with a compositing alpha mode.
pub fn is_winit_host_transparent(host: &WinitHost) -> bool {
    let state = &host.application.state;
    state.alive.load(Ordering::Acquire) && state.gpu.as_ref().is_some_and(|gpu| gpu.transparent)
}

impl WinitHost {
    /// Create a cross-thread wake handle for this window's shared event loop.
    pub fn wake_handle(&self) -> Option<flight_host_platform_native::desktop::NativeWakeHandle> {
        self.event_loop
            .event_loop
            .try_borrow()
            .ok()?
            .as_ref()
            .map(|_| self.event_loop.wake.handle())
    }
}
