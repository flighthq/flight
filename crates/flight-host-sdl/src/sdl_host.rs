//! SDL event-loop, native-resource, and capability implementation.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state, sugar-delegates) This native host owns SDL and GPU platform values, Flight's f64 geometry/clock boundary, its monotonic clock, and queued native commands

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::{CString, c_void};
use std::fmt;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use flight_app::{
    AppFrameCallback, AppProviderFuture, AppUnsubscribe, AppWindow, FullscreenTargetHandle,
    HostAppLocaleCapability, HostAppLoopCapability, HostAppPathCapability,
    HostElementFullscreenCapability, HostWindowAppearanceCapability, HostWindowAttachCapability,
    HostWindowAttentionCapability, HostWindowCapabilities, HostWindowFocusCapability,
    HostWindowFullscreenCapability, HostWindowGeometryCapability, HostWindowLifecycleCapability,
    HostWindowSizeConstraintsCapability, HostWindowStateCapability, HostWindowVisibilityCapability,
    HostWindowZOrderCapability, WindowAttachmentOwnership, WindowBounds,
    WindowCloseRequestListener, WindowExposeListener, WindowMoveListener, WindowOptions,
    WindowResizeListener, WindowResizeTargetHandle, WindowStateListener, WindowVisibilityListener,
};
use flight_entity::{Ref, allocate_entity};
use flight_geometry::Vector2;
use flight_host::{
    FrameRequestHandle, HostSpawnCapability, InputIngressSource, NativeSurfaceHandle,
    NativeWindowHandle, ProviderRef, WgpuDevice,
};
use flight_input::{
    GamepadMapping, GamepadRumbleOptions, HostInputCursorPositionCapability,
    HostInputDropFileCapability, HostInputFocusCapability, HostInputGamepadRumbleCapability,
    HostInputIngressCapability, HostInputPointerLockCapability, HostInputTextInputCapability,
    InputGamepadConnectData, InputIngressAttach, InputIngressSink, InputPointerLockExitFuture,
    InputPointerLockExitOutcome, InputPointerLockExitReason, InputPointerLockRequestFuture,
    InputPointerLockRequestOutcome, InputPointerLockRequestReason, InputTargetHandle,
};
use flight_interaction::CursorBackend;
use flight_lifecycle::{
    AppLaunchKind, AppLifecycleState, HostLifecycleCapability, LifecycleListener,
    LifecycleUnsubscribe,
};
use flight_power::{HostPowerCapabilities, HostPowerKeepAwakeCapability};
use flight_render_gl::GlContextToken;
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
    GlContextOptions, GpuCanvasAlphaMode, HostCanvasCapabilities, HostCanvasCapability,
    HostGlCapabilities, HostGlCapability, HostSurfaceCapabilities, HostSurfaceDisplayCapability,
    HostSurfaceResizeCapability, HostWgpuCapabilities, HostWgpuCapability, SurfaceBase, SurfaceRef,
    WgpuHostAcquisition, WgpuHostAcquisitionOptions, WgpuHostAcquisitionOwnership,
    WgpuPresentationSurface, WgpuProviderFuture, WgpuSurfaceAttachResult, WgpuSurfaceAttachment,
    allocate_surface, create_wgpu_host_acquisition, get_surface_handle,
};
use futures::channel::oneshot;
use futures::executor::block_on;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use sdl3::event::{Event, EventWatch, EventWatchCallback, WindowEvent};
use sdl3::gamepad::Gamepad;
use sdl3::joystick::{Joystick, JoystickId};
use sdl3::keyboard::Mod;
use sdl3::mouse::{Cursor, MouseButton, MouseState};
use sdl3::pixels::PixelFormat;
use sdl3::rect::Rect;
use sdl3::surface::Surface;
use sdl3::video::{
    Display, DisplayMode, FlashOperation, GLContext, GLProfile, SwapInterval, Window, WindowPos,
};
use sdl3::{EventPump, GamepadSubsystem, JoystickSubsystem, Sdl, VideoSubsystem};

use crate::native_cursor::translate_sdl_cursor;
use crate::native_locale::create_sdl_app_locale_capability;
use crate::native_power::{
    SdlKeepAwakeCommand, SdlKeepAwakeOwner, SdlKeepAwakeState, apply_sdl_keep_awake_command,
    create_sdl_keep_awake_capability, destroy_sdl_keep_awake_state,
};
use crate::{
    SdlGamepadIdMap, build_sdl_gamepad_axis_data, build_sdl_gamepad_button_data,
    build_sdl_keyboard_data, build_sdl_pointer_data, build_sdl_raw_gamepad_axis_data,
    build_sdl_raw_gamepad_button_data, build_sdl_text_data, build_sdl_touch_data,
    build_sdl_trigger_data, build_sdl_wheel_data, connect_sdl_gamepad_id,
    create_sdl_gamepad_id_map, disconnect_sdl_gamepad_id, get_sdl_gamepad_id,
    get_sdl_gamepad_joystick_id, translate_sdl_mouse_button,
};

mod desktop;
#[cfg(test)]
mod get_opaque_window_composite_alpha_mode_test;
#[cfg(test)]
mod gl_context_reset_test;

/// Selects the one renderer initialized for an SDL host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SdlHostRenderBackend {
    Gl,
    #[default]
    Wgpu,
    /// The caller owns presentation. Create neither a GL context nor a WGPU surface.
    None,
}

/// Weak reference to one particular GL context, invalidated on loss or destruction.
#[derive(Clone, Debug)]
pub struct SdlGlShareSource {
    owner: std::rc::Weak<GlOwner>,
    state: Weak<ProviderState>,
}

impl PartialEq for SdlGlShareSource {
    fn eq(&self, other: &Self) -> bool {
        self.owner.ptr_eq(&other.owner)
    }
}

struct GlOwner {
    context: GLContext,
    window: Window,
    shared: bool,
}

impl SdlHost {
    /// Names this host as a source without extending its lifetime or making it current.
    pub fn gl_share_source(&self) -> Option<SdlGlShareSource> {
        if !self.state.is_alive_on_creator_thread() || self.state.gl_lost.load(Ordering::Acquire) {
            return None;
        }
        self.native
            .gl_context
            .as_ref()
            .map(|owner| SdlGlShareSource {
                owner: Rc::downgrade(owner),
                state: Arc::downgrade(&self.state),
            })
    }

    /// True only when this context verified access to the named source's objects.
    pub fn shares_gl_objects(&self) -> bool {
        self.state.is_alive_on_creator_thread()
            && !self.state.gl_lost.load(Ordering::Acquire)
            && self.native.gl_context.as_ref().is_some_and(|gl| gl.shared)
    }
}

// SDL uses the current context and a process-wide creation attribute. Set both explicitly,
// and clear the attribute immediately even when the driver rejects context creation.
fn try_shared_context(window: &Window, source: &SdlGlShareSource) -> Option<GLContext> {
    let state = source.state.upgrade()?;
    if !state.is_alive_on_creator_thread() || state.gl_lost.load(Ordering::Acquire) {
        return None;
    }
    let owner = source.owner.upgrade()?;
    owner.window.gl_make_current(&owner.context).ok()?;
    // A fresh context has no program objects. Probe with an unlinked program so no application
    // bindings, shader state or texture units in the source need to change.
    let create = sdl_gl_get_proc_address("glCreateProgram");
    let delete = sdl_gl_get_proc_address("glDeleteProgram");
    if create.is_null() || delete.is_null() {
        return None;
    }
    // SAFETY: core entry points loaded with their defining context current.
    let create =
        unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn() -> u32>(create) };
    let delete =
        unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn(u32)>(delete) };
    let program = unsafe { create() };
    if program == 0 {
        return None;
    }
    use sdl3::sys::video::{SDL_GL_SetAttribute, SDL_GLAttr};
    let attr = SDL_GLAttr::SHARE_WITH_CURRENT_CONTEXT;
    let context = if unsafe { SDL_GL_SetAttribute(attr, 1) } {
        let result = window.gl_create_context();
        unsafe { SDL_GL_SetAttribute(attr, 0) };
        result.ok()
    } else {
        None
    };
    let shared = context.as_ref().is_some_and(|child| {
        if !child.is_current() {
            return false;
        }
        let is_program = sdl_gl_get_proc_address("glIsProgram");
        if is_program.is_null() {
            return false;
        }
        // SAFETY: the child is current and glIsProgram accepts any GLuint.
        let check = unsafe {
            std::mem::transmute::<*const c_void, unsafe extern "system" fn(u32) -> u8>(is_program)
        };
        unsafe { check(program) != 0 }
    });
    if owner.window.gl_make_current(&owner.context).is_ok() {
        unsafe { delete(program) };
    }
    context.filter(|_| shared)
}

/// Options applied before the host creates its one native window.
#[derive(Clone, Debug, PartialEq)]
pub struct SdlHostOptions {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub visible: bool,
    /// Whether the window opens with native chrome (title bar and border).
    pub frame: bool,
    /// Request a window with per-pixel alpha.
    pub transparent: bool,
    pub render_backend: SdlHostRenderBackend,
    /// Optional source for GL object sharing. An unavailable source falls back to isolation.
    pub gl_share_with: Option<SdlGlShareSource>,
    pub gl_context_options: Option<GlContextOptions>,
    /// Additional SDL GameControllerDB mapping rows applied before devices are enumerated.
    pub gamepad_mappings: Vec<String>,
}

/// Structured host failure; [`explain_sdl_host_failure`] supplies the user-facing diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SdlHostFailure {
    pub kind: SdlHostFailureKind,
    pub message: String,
}

/// The stage at which host creation or execution failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdlHostFailureKind {
    Adapter,
    Device,
    EventPump,
    Gamepad,
    GlContext,
    RawHandle,
    RunLoop,
    Sdl,
    Surface,
    Thread,
    Video,
    Window,
}

/// Result of one non-blocking SDL event pump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdlPumpStatus {
    Continue,
    Exit(i32),
}

struct ProviderIdentity;

struct SdlSurfaceIdentity;

struct InputAttachment {
    active: AtomicBool,
    sink: InputIngressSink,
}

#[derive(Default)]
struct InputAttachments {
    gamepad: Vec<Arc<InputAttachment>>,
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

struct SdlCursorBackend {
    state: Arc<ProviderState>,
}

struct GlSubscription {
    active: AtomicBool,
    lost: Arc<dyn Fn() + Send + Sync>,
    restored: Arc<dyn Fn() + Send + Sync>,
}

struct FocusSubscription {
    active: AtomicBool,
    focus: Arc<dyn Fn() + Send + Sync>,
    blur: Arc<dyn Fn() + Send + Sync>,
}

type GlGetGraphicsResetStatus = unsafe extern "system" fn() -> u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputAttachmentKind {
    Gamepad,
    Keyboard,
    Pointer,
    RelativePointer,
    Text,
    Wheel,
}

enum SdlWindowCommand {
    AlwaysOnTop(bool),
    Attention(FlashOperation),
    Center,
    Close,
    Configure {
        title: String,
        width: f32,
        height: f32,
        position: Option<(i32, i32)>,
        resizable: bool,
        frame: bool,
        fullscreen: bool,
        minimized: bool,
        maximized: bool,
        visible: bool,
    },
    Cursor(Option<String>),
    // Element fullscreen and an off-thread pointer lock report whether SDL applied the change on the
    // next pump; a command dropped unapplied (host shut down) drops its sender, which reads as not
    // applied.
    ElementFullscreen(bool, oneshot::Sender<bool>),
    Focus,
    Fullscreen(bool),
    GamepadRumble(i32, GamepadRumbleOptions),
    Hide,
    KeepAwake(SdlKeepAwakeCommand),
    Maximize,
    Minimize,
    PointerLock(bool, oneshot::Sender<bool>),
    Position(i32, i32),
    ReconfigureWgpu(u32, u32),
    Restore,
    SetIcon {
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    },
    SetMaximumSize(u32, u32),
    SetMinimumSize(u32, u32),
    SetFrame(bool),
    SetOpacity(f32),
    SetResizable(bool),
    SetSize(u32, u32),
    SetTitle(String),
    TextInput(bool),
    TextInputArea(Rect),
    WarpCursor(f32, f32),
    Show,
}

struct SdlWgpuSurfaceOwner {
    surface: Mutex<Option<wgpu::Surface<'static>>>,
    frame_lease: Arc<AtomicUsize>,
}

#[derive(Clone)]
struct SdlWgpuShared {
    owner: Weak<SdlWgpuSurfaceOwner>,
    configuration: Arc<Mutex<wgpu::SurfaceConfiguration>>,
    native: WgpuNativeDevice,
    device: WgpuDevice,
    context: flight_host::WgpuSurfaceContext,
    format: wgpu::TextureFormat,
}

struct SdlWgpuNativeResources {
    _instance: wgpu::Instance,
    _adapter: wgpu::Adapter,
    owner: Arc<SdlWgpuSurfaceOwner>,
    shared: SdlWgpuShared,
}

struct SdlWgpuCanvasContext {
    owner: Weak<SdlWgpuSurfaceOwner>,
    configuration: Arc<Mutex<wgpu::SurfaceConfiguration>>,
    alive: Arc<AtomicBool>,
    creator_thread: ThreadId,
}

struct ProviderState {
    provider: ProviderRef,
    source_handle: Arc<dyn Any + Send + Sync>,
    window_address: usize,
    backend: SdlHostRenderBackend,
    alive: Arc<AtomicBool>,
    creator_thread: ThreadId,
    canvas_surfaces: Mutex<BTreeSet<usize>>,
    start: Instant,
    // What the host reports now. SDL's event watch moves it to background as the event is sent.
    lifecycle: AtomicU32,
    // What listeners last heard; the pump brings them up to date.
    lifecycle_notified: AtomicU32,
    exit_code: AtomicI32,
    window_x: AtomicI32,
    window_y: AtomicI32,
    logical_width: AtomicU32,
    logical_height: AtomicU32,
    physical_width: AtomicU32,
    physical_height: AtomicU32,
    scale_factor: AtomicU32,
    next_frame_handle: AtomicI32,
    frame_callbacks: Mutex<BTreeMap<i32, AppFrameCallback>>,
    input: Mutex<InputAttachments>,
    modifiers: Mutex<Mod>,
    pointer_position: Mutex<(f32, f32)>,
    pointer_buttons: AtomicU32,
    fullscreen: AtomicBool,
    touch_ids: Mutex<BTreeMap<(u64, u64), i32>>,
    touch_device_ids: Mutex<BTreeMap<u64, i32>>,
    primary_touch: Mutex<Option<(u64, u64)>>,
    gamepads: Mutex<BTreeMap<i32, InputGamepadConnectData>>,
    trigger_buttons: Mutex<BTreeMap<(i32, i32), bool>>,
    commands: Mutex<Vec<SdlWindowCommand>>,
    keep_awake: Mutex<SdlKeepAwakeState>,
    displays: Mutex<Vec<Display>>,
    screens: Mutex<Vec<ScreenInfo>>,
    close_listeners: Mutex<Vec<Arc<CloseSubscription>>>,
    drop_file_listeners: Mutex<Vec<Arc<Listener<dyn Fn(&str) + Send + Sync>>>>,
    focus_listeners: Mutex<Vec<Arc<FocusSubscription>>>,
    fullscreen_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool) + Send + Sync>>>>,
    lifecycle_listeners: Mutex<Vec<Arc<Listener<dyn Fn() + Send + Sync>>>>,
    move_listeners: Mutex<Vec<Arc<Listener<dyn Fn(f32, f32) + Send + Sync>>>>,
    resize_listeners: Mutex<Vec<Arc<Listener<dyn Fn(f32, f32, f64) + Send + Sync>>>>,
    state_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool, bool) + Send + Sync>>>>,
    visibility_listeners: Mutex<Vec<Arc<Listener<dyn Fn(bool) + Send + Sync>>>>,
    expose_listeners: Mutex<Vec<Arc<Listener<dyn Fn() + Send + Sync>>>>,
    // The one app window attached to the host's own native window, and who owns that window.
    attachment: Mutex<Option<(Weak<RwLock<AppWindow>>, WindowAttachmentOwnership)>>,
    gl_lost: AtomicBool,
    gl_subscriptions: Mutex<Vec<Arc<GlSubscription>>>,
    gpu: Option<SdlWgpuShared>,
    gl_options: Option<GlContextOptions>,
    // The token `acquire` lends for the current context. A replacement mints a new one, so a token
    // acquired before the replacement never names the new context.
    gl_token: Mutex<Option<flight_host::GlContext>>,
}

// SDL sends the background events for handling as they are sent: on mobile the process may be
// suspended before the next pump. The watch records background at once; listeners hear it at the
// pump.
struct SdlLifecycleWatch(Arc<ProviderState>);

struct SdlNativeState {
    event_loop: Option<Rc<SdlEventLoopShared>>,
    events: Rc<RefCell<VecDeque<QueuedEvent>>>,
    lifecycle_watch: Option<EventWatch<SdlLifecycleWatch>>,
    window_id: u32,
    sdl: Option<Sdl>,
    video: Option<VideoSubsystem>,
    gamepad: Option<GamepadSubsystem>,
    joystick: Option<JoystickSubsystem>,
    gamepads: BTreeMap<JoystickId, Gamepad>,
    joysticks: BTreeMap<JoystickId, Joystick>,
    gamepad_ids: SdlGamepadIdMap,
    cursor: Option<Cursor>,
    gpu: Option<SdlWgpuNativeResources>,
    gl_context: Option<Rc<GlOwner>>,
    // The attribute choices the window's context was finally created with, so a replacement
    // context matches the window's visual and the original request.
    gl_request_srgb: bool,
    gl_reset_requested: bool,
    get_graphics_reset_status: Option<GlGetGraphicsResetStatus>,
    window: Option<Window>,
}

static SDL_HOST_LIVE: AtomicBool = AtomicBool::new(false);

/// Owns the process's one SDL context, its video, gamepad and joystick subsystems, and its single
/// event pump, shared by every window created on it. Windows hold the shared state too, so the
/// loop may be dropped before or after any of its windows; SDL shuts down with the last of them.
pub struct SdlEventLoop {
    shared: Rc<SdlEventLoopShared>,
}

#[derive(Clone)]
struct QueuedEvent {
    event: Event,
    drop_id: u64,
}

// Group before fan-out so a windowless drop has the same ID in every window. Zero is
// the broadcast stream, independent of any window-specific drop in progress.
#[derive(Default)]
struct DropGroups {
    last_id: u64,
    active: BTreeMap<u32, u64>,
}

impl DropGroups {
    fn next_id(&mut self) -> u64 {
        self.last_id = self.last_id.wrapping_add(1).max(1);
        self.last_id
    }

    fn queue(&mut self, event: Event) -> QueuedEvent {
        let drop_id = match &event {
            Event::DropBegin { window_id, .. } => {
                let id = self.next_id();
                self.active.insert(*window_id, id);
                id
            }
            Event::DropComplete { window_id, .. } => self
                .active
                .remove(window_id)
                .unwrap_or_else(|| self.next_id()),
            Event::DropFile { window_id, .. } | Event::DropText { window_id, .. } => self
                .active
                .get(window_id)
                .copied()
                .unwrap_or_else(|| self.next_id()),
            _ => 0,
        };
        QueuedEvent { event, drop_id }
    }
}

// SDL keeps one event queue per process. The first window pump in a turn drains it and routes each
// event to the queue of the window it names; events that name no window reach every live window.
struct SdlEventLoopShared {
    wake: flight_host_platform_native::desktop::NativeWakeSource,
    created_thread: ThreadId,
    sdl: Sdl,
    video: VideoSubsystem,
    gamepad: GamepadSubsystem,
    joystick: JoystickSubsystem,
    event_pump: RefCell<Option<EventPump>>,
    wake_event: u32,
    drops: RefCell<DropGroups>,
    windows: RefCell<Vec<(u32, std::rc::Weak<RefCell<VecDeque<QueuedEvent>>>)>>,
}

/// Owns one SDL context, window, event pump, and the capabilities backed by that window.
pub struct SdlHost {
    #[cfg(target_os = "linux")]
    pointer_constraint: flight_host_platform_native::desktop::PointerConstraint,
    drop_listener: Option<flight_host_platform_native::desktop::DropListener>,
    theme_observer: flight_host_platform_native::desktop::ThemeObserver,
    render_target: std::cell::OnceCell<flight_render_wgpu::WgpuRenderTarget>,
    created_thread: ThreadId,
    native: SdlNativeState,
    native_canvas_host: flight_host_canvas::NativeCanvasHost,
    state: Arc<ProviderState>,
    canvas_capabilities: HostCanvasCapabilities,
    window_capabilities: HostWindowCapabilities,
    app_locale_capability: HostAppLocaleCapability,
    app_loop_capability: HostAppLoopCapability,
    app_path_capability: HostAppPathCapability,
    lifecycle_capability: HostLifecycleCapability,
    power_capabilities: HostPowerCapabilities,
    screen_capabilities: HostScreenCapabilities,
    shell_external_capability: HostShellExternalCapability,
    cursor_backend: Arc<dyn CursorBackend>,
    input_drop_file_capability: HostInputDropFileCapability,
    input_focus_capability: HostInputFocusCapability,
    input_ingress_capability: HostInputIngressCapability,
    input_cursor_position_capability: HostInputCursorPositionCapability,
    input_text_input_capability: HostInputTextInputCapability,
    gamepad_rumble_capability: HostInputGamepadRumbleCapability,
    surface_capabilities: HostSurfaceCapabilities,
    wgpu_capabilities: HostWgpuCapabilities,
    gl_capabilities: HostGlCapabilities,
    input_source: InputIngressSource,
    native_window: NativeWindowHandle,
    surface: SurfaceRef,
    targets: SdlWindowTargets,
    element_fullscreen_capability: HostElementFullscreenCapability,
    pointer_lock_capability: HostInputPointerLockCapability,
    close_requested_in_pump: bool,
    _not_send: PhantomData<Rc<()>>,
}

// The host's window is the one element it can make fullscreen, lock the pointer to, or report the
// content-box size of, so it mints one provider-bound target of each kind for it.
#[derive(Clone)]
struct SdlWindowTargets {
    fullscreen: Ref<FullscreenTargetHandle>,
    pointer_lock: Ref<InputTargetHandle>,
    resize: Ref<WindowResizeTargetHandle>,
}

fn create_app_loop_capability(state: &Arc<ProviderState>) -> HostAppLoopCapability {
    let request_state = state.clone();
    let cancel_state = state.clone();
    let now_state = state.clone();
    return HostAppLoopCapability {
        provider: state.provider.clone(),
        now: Arc::new(move || now_state.now()),
        request_frame: Arc::new(move |callback| {
            let mut callbacks = request_state.frame_callbacks.lock().unwrap();
            if !request_state.alive.load(Ordering::Acquire) {
                return FrameRequestHandle(0);
            }
            let handle = request_state
                .next_frame_handle
                .fetch_add(1, Ordering::AcqRel)
                .max(1);
            callbacks.insert(handle, callback);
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

fn create_sdl_power_capabilities(state: &Arc<ProviderState>) -> HostPowerCapabilities {
    return HostPowerCapabilities {
        keep_awake: Some(create_sdl_keep_awake_capability(state, &state.provider)),
        ..HostPowerCapabilities::default()
    };
}

fn create_canvas_capabilities(
    state: &Arc<ProviderState>,
    native_host: &flight_host_canvas::NativeCanvasHost,
) -> HostCanvasCapabilities {
    let native = flight_host_canvas::get_native_canvas_host_capability(native_host);
    let acquire = native.acquire.clone();
    let create_surface = native.create_surface.clone();
    let destroy_surface = native.destroy_surface.clone();
    let release = native.release.clone();
    let acquire_state = state.clone();
    let create_state = state.clone();
    let destroy_state = state.clone();
    let release_state = state.clone();
    return HostCanvasCapabilities {
        context: Some(HostCanvasCapability {
            provider: state.provider.clone(),
            acquire: Arc::new(move |surface, options| {
                if !acquire_state.is_alive_on_creator_thread() {
                    return None;
                }
                return acquire(surface, options);
            }),
            create: Arc::new(|_window, _width, _height, _options| None),
            create_surface: Arc::new(move |width, height| {
                if !create_state.is_alive_on_creator_thread() {
                    return None;
                }
                let surface = create_surface(width, height)?;
                create_state
                    .canvas_surfaces
                    .lock()
                    .unwrap()
                    .insert(Arc::as_ptr(&surface) as usize);
                return Some(surface);
            }),
            destroy_surface: Arc::new(move |surface| {
                if !destroy_state.is_alive_on_creator_thread() {
                    return;
                }
                if destroy_state
                    .canvas_surfaces
                    .lock()
                    .unwrap()
                    .remove(&(Arc::as_ptr(surface) as usize))
                {
                    destroy_surface(surface);
                }
            }),
            release: Arc::new(move |surface| {
                if release_state.is_alive_on_creator_thread() {
                    release(surface);
                }
            }),
            set_text_raster: None,
        }),
    };
}

fn create_element_fullscreen_capability(
    state: &Arc<ProviderState>,
    targets: &SdlWindowTargets,
) -> HostElementFullscreenCapability {
    let request_state = state.clone();
    let exit_state = state.clone();
    let window_target = targets.fullscreen.clone();
    let subscribe_state = state.clone();
    return HostElementFullscreenCapability {
        provider: state.provider.clone(),
        exit: Arc::new(move || {
            request_window_change(&exit_state, |sender| {
                SdlWindowCommand::ElementFullscreen(false, sender)
            })
        }),
        // Only the host window's own target can enter fullscreen; any other target is not an
        // element this host owns, so the request settles false without touching the window.
        request: Arc::new(move |target: &Ref<FullscreenTargetHandle>| {
            if !Arc::ptr_eq(target, &window_target) {
                return Box::pin(async { Ok(false) }) as AppProviderFuture<bool>;
            }
            return request_window_change(&request_state, |sender| {
                SdlWindowCommand::ElementFullscreen(true, sender)
            });
        }),
        subscribe: Some(Arc::new(move |callback| {
            if !subscribe_state.alive.load(Ordering::Acquire) {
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

fn create_gl_capabilities(state: &Arc<ProviderState>) -> HostGlCapabilities {
    if state.gl_token.lock().unwrap().is_none() {
        return HostGlCapabilities::default();
    }
    let create_state = state.clone();
    let acquire_state = state.clone();
    let release_state = state.clone();
    let subscribe_state = state.clone();
    return HostGlCapabilities {
        context: Some(HostGlCapability {
            provider: state.provider.clone(),
            create: Arc::new(move |_window, width, height, options| {
                if !create_state.alive.load(Ordering::Acquire)
                    || create_state.gl_lost.load(Ordering::Acquire)
                    || !create_state.matches_gl_options(options)
                {
                    return None;
                }
                create_state
                    .physical_width
                    .store(width.max(0.0) as u32, Ordering::Release);
                create_state
                    .physical_height
                    .store(height.max(0.0) as u32, Ordering::Release);
                Some(NativeSurfaceHandle {
                    provider: create_state.provider.clone(),
                    handle: create_state.source_handle.clone(),
                })
            }),
            acquire: Arc::new(move |surface, options| {
                if !acquire_state.alive.load(Ordering::Acquire)
                    || acquire_state.gl_lost.load(Ordering::Acquire)
                    || !acquire_state.is_our_surface(surface)
                    || !acquire_state.matches_gl_options(options)
                {
                    return None;
                }
                acquire_state.gl_token.lock().unwrap().clone()
            }),
            release: Arc::new(move |surface| {
                if release_state.is_our_surface(surface) {
                    // The SDL native context belongs to the host, not an acquisition record.
                }
            }),
            subscribe: Arc::new(move |surface, lost, restored| {
                if !subscribe_state.alive.load(Ordering::Acquire)
                    || !subscribe_state.is_our_surface(surface)
                {
                    return Arc::new(|| {});
                }
                let subscription = Arc::new(GlSubscription {
                    active: AtomicBool::new(true),
                    lost,
                    restored,
                });
                // A subscriber joining during a loss hears it at once and stays subscribed, so a
                // later `restore_sdl_host_gl_context` reaches it too.
                let lost_now = {
                    let mut subscriptions = subscribe_state.gl_subscriptions.lock().unwrap();
                    subscriptions.push(subscription.clone());
                    subscribe_state.gl_lost.load(Ordering::Acquire)
                };
                if lost_now {
                    (subscription.lost)();
                }
                Arc::new(move || subscription.active.store(false, Ordering::Release))
            }),
        }),
    };
}

#[cfg(not(target_os = "android"))]
fn sdl_display_handle(window: &Window) -> Result<DisplayHandle<'_>, HandleError> {
    return window.display_handle();
}

#[cfg(not(target_os = "android"))]
fn sdl_window_handle(window: &Window) -> Result<WindowHandle<'_>, HandleError> {
    return window.window_handle();
}

#[cfg(target_os = "android")]
fn sdl_display_handle(_: &Window) -> Result<DisplayHandle<'_>, HandleError> {
    // SAFETY: Android's display handle contains no borrowed pointers.
    return Ok(unsafe {
        DisplayHandle::borrow_raw(raw_window_handle::AndroidDisplayHandle::new().into())
    });
}

#[cfg(target_os = "android")]
fn sdl_window_handle(window: &Window) -> Result<WindowHandle<'_>, HandleError> {
    // SAFETY: query on the owning thread each time. SDL replaces this borrowed pointer
    // when the activity recreates its surface. Never retain it across suspension.
    unsafe {
        let properties = sdl3::sys::video::SDL_GetWindowProperties(window.raw());
        let pointer = sdl3::sys::properties::SDL_GetPointerProperty(
            properties,
            c"SDL.window.android.window".as_ptr(),
            std::ptr::null_mut(),
        );
        let pointer = std::ptr::NonNull::new(pointer).ok_or(HandleError::Unavailable)?;
        let handle = raw_window_handle::AndroidNdkWindowHandle::new(pointer);
        return Ok(WindowHandle::borrow_raw(handle.into()));
    }
}

fn create_sdl_presentation_surface(
    instance: &wgpu::Instance,
    window: &Window,
) -> Result<wgpu::Surface<'static>, SdlHostFailure> {
    let raw_display_handle = sdl_display_handle(window)
        .map_err(|error| failure(SdlHostFailureKind::RawHandle, error))?
        .as_raw();
    let raw_window_handle = sdl_window_handle(window)
        .map_err(|error| failure(SdlHostFailureKind::RawHandle, error))?
        .as_raw();
    // SAFETY: SdlNativeState is the sole strong owner of this surface and explicitly drops it
    // before its SDL Window. The raw display/window handles remain valid throughout that interval.
    let surface = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(raw_display_handle),
            raw_window_handle,
        })
    }
    .map_err(|error| failure(SdlHostFailureKind::Surface, error))?;
    return Ok(surface);
}

fn create_gpu_resources(
    provider: ProviderRef,
    alive: Arc<AtomicBool>,
    window: &Window,
    transparent: bool,
) -> Result<SdlWgpuNativeResources, SdlHostFailure> {
    let instance = wgpu::Instance::default();
    let surface = create_sdl_presentation_surface(&instance, window)?;
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        ..wgpu::RequestAdapterOptions::default()
    }))
    .map_err(|error| failure(SdlHostFailureKind::Adapter, error))?;
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("flight-host-sdl-device"),
        required_features: get_wgpu_requested_features(&adapter),
        required_limits: get_wgpu_requested_limits(
            &adapter,
            wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        ),
        ..wgpu::DeviceDescriptor::default()
    }))
    .map_err(|error| failure(SdlHostFailureKind::Device, error))?;
    let (width, height) = window.size_in_pixels();
    let mut configuration = surface
        .get_default_config(&adapter, width.max(1), height.max(1))
        .ok_or_else(|| {
            failure(
                SdlHostFailureKind::Surface,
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
                SdlHostFailureKind::Surface,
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
    let owner = Arc::new(SdlWgpuSurfaceOwner {
        surface: Mutex::new(Some(surface)),
        frame_lease: Arc::new(AtomicUsize::new(0)),
    });
    let configuration = Arc::new(Mutex::new(configuration));
    let mut native = create_wgpu_native_device(device, queue, create_host_spawn(provider.clone()));
    native.downlevel = Some(adapter.get_downlevel_capabilities());
    let device = WgpuDevice {
        provider: provider.clone(),
        handle: Arc::new(native.clone()),
    };
    let canvas: Arc<dyn WgpuCanvasContext> = Arc::new(SdlWgpuCanvasContext {
        owner: Arc::downgrade(&owner),
        configuration: configuration.clone(),
        alive: alive.clone(),
        creator_thread: std::thread::current().id(),
    });
    let context = create_wgpu_surface_context(provider, canvas);
    let shared = SdlWgpuShared {
        owner: Arc::downgrade(&owner),
        configuration,
        native,
        device,
        context,
        format,
    };
    return Ok(SdlWgpuNativeResources {
        _instance: instance,
        _adapter: adapter,
        owner,
        shared,
    });
}

fn create_host_spawn(provider: ProviderRef) -> HostSpawnCapability {
    return HostSpawnCapability {
        provider,
        spawn: Arc::new(|future| {
            std::thread::spawn(move || block_on(future));
        }),
    };
}

fn create_input_drop_file_capability(
    state: &Arc<ProviderState>,
    target: &Ref<InputTargetHandle>,
) -> HostInputDropFileCapability {
    let subscribe_state = state.clone();
    let window_target = target.clone();
    let window_target_address = {
        let target = window_target.read().unwrap();
        &*target as *const InputTargetHandle as usize
    };
    return HostInputDropFileCapability {
        provider: state.provider.clone(),
        subscribe: Arc::new(move |target, callback| {
            let _held_target = &window_target;
            if !subscribe_state.alive.load(Ordering::Acquire)
                || target as *const InputTargetHandle as usize != window_target_address
            {
                return Arc::new(|| {});
            }
            let (listener, release) = active_listener(callback);
            subscribe_state
                .drop_file_listeners
                .lock()
                .unwrap()
                .push(listener);
            return release;
        }),
    };
}

fn create_input_focus_capability(
    state: &Arc<ProviderState>,
    target: &Ref<InputTargetHandle>,
) -> HostInputFocusCapability {
    let subscribe_state = state.clone();
    let window_target = target.clone();
    let window_target_address = {
        let target = window_target.read().unwrap();
        &*target as *const InputTargetHandle as usize
    };
    return HostInputFocusCapability {
        provider: state.provider.clone(),
        subscribe: Arc::new(move |target, focus, blur| {
            let _held_target = &window_target;
            if !subscribe_state.alive.load(Ordering::Acquire)
                || target as *const InputTargetHandle as usize != window_target_address
            {
                return Arc::new(|| {});
            }
            let subscription = Arc::new(FocusSubscription {
                active: AtomicBool::new(true),
                focus,
                blur,
            });
            subscribe_state
                .focus_listeners
                .lock()
                .unwrap()
                .push(subscription.clone());
            return Arc::new(move || subscription.active.store(false, Ordering::Release));
        }),
    };
}

fn create_input_ingress_capability(state: &Arc<ProviderState>) -> HostInputIngressCapability {
    return HostInputIngressCapability {
        provider: state.provider.clone(),
        attach_gamepad: attach_input(state.clone(), InputAttachmentKind::Gamepad),
        attach_keyboard: attach_input(state.clone(), InputAttachmentKind::Keyboard),
        attach_pointer: attach_input(state.clone(), InputAttachmentKind::Pointer),
        attach_relative_pointer: attach_input(state.clone(), InputAttachmentKind::RelativePointer),
        attach_text: attach_input(state.clone(), InputAttachmentKind::Text),
        attach_wheel: attach_input(state.clone(), InputAttachmentKind::Wheel),
    };
}

fn create_input_cursor_position_capability(
    state: &Arc<ProviderState>,
) -> HostInputCursorPositionCapability {
    let set_position_state = state.clone();
    return HostInputCursorPositionCapability {
        provider: state.provider.clone(),
        set_position: Arc::new(move |source, x, y| {
            if !set_position_state.alive.load(Ordering::Acquire)
                || !set_position_state.is_our_source(source)
                || !x.is_finite()
                || !y.is_finite()
                || x < f64::from(f32::MIN)
                || x > f64::from(f32::MAX)
                || y < f64::from(f32::MIN)
                || y > f64::from(f32::MAX)
            {
                return false;
            }
            set_position_state.enqueue(SdlWindowCommand::WarpCursor(x as f32, y as f32));
            return true;
        }),
    };
}

fn create_input_text_input_capability(state: &Arc<ProviderState>) -> HostInputTextInputCapability {
    let set_rectangle_state = state.clone();
    return HostInputTextInputCapability {
        provider: state.provider.clone(),
        set_candidate_rectangle: Arc::new(move |source, rectangle| {
            if !set_rectangle_state.alive.load(Ordering::Acquire)
                || !set_rectangle_state.is_our_source(source)
            {
                return false;
            }
            let Some(rectangle) = crate::input_translation::build_sdl_text_input_area(rectangle)
            else {
                return false;
            };
            set_rectangle_state.enqueue(SdlWindowCommand::TextInputArea(rectangle));
            return true;
        }),
    };
}

fn create_gamepad_rumble_capability(
    state: &Arc<ProviderState>,
) -> HostInputGamepadRumbleCapability {
    let play_state = state.clone();
    let reset_state = state.clone();
    return HostInputGamepadRumbleCapability {
        provider: state.provider.clone(),
        play: Arc::new(move |gamepad, options| {
            if !play_state.alive.load(Ordering::Acquire)
                || !play_state.gamepads.lock().unwrap().contains_key(&gamepad)
            {
                return false;
            }
            play_state.enqueue(SdlWindowCommand::GamepadRumble(gamepad, *options));
            return true;
        }),
        reset: Arc::new(move |gamepad| {
            if !reset_state.alive.load(Ordering::Acquire)
                || !reset_state.gamepads.lock().unwrap().contains_key(&gamepad)
            {
                return false;
            }
            reset_state.enqueue(SdlWindowCommand::GamepadRumble(
                gamepad,
                GamepadRumbleOptions::default(),
            ));
            return true;
        }),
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

fn create_pointer_lock_capability(
    state: &Arc<ProviderState>,
    targets: &SdlWindowTargets,
) -> HostInputPointerLockCapability {
    let request_state = state.clone();
    let exit_state = state.clone();
    // The request receives the target already borrowed out of its lock, so it is compared by the
    // address of its value. The closure holds a share of the target, which keeps that address
    // fixed for as long as the capability can be called.
    let window_target = targets.pointer_lock.clone();
    let window_target_address = {
        let target = window_target.read().unwrap();
        &*target as *const InputTargetHandle as usize
    };
    return HostInputPointerLockCapability {
        provider: state.provider.clone(),
        exit: Arc::new(move || -> InputPointerLockExitFuture {
            if !exit_state.alive.load(Ordering::Acquire) {
                return Box::pin(async {
                    InputPointerLockExitOutcome {
                        reason: InputPointerLockExitReason::ApiUnavailable,
                    }
                });
            }
            if exit_state.is_alive_on_creator_thread() {
                let reason = if sdl_apply_pointer_lock(exit_state.window_address, false) {
                    InputPointerLockExitReason::Ok
                } else {
                    InputPointerLockExitReason::OperationFailed
                };
                return Box::pin(async move { InputPointerLockExitOutcome { reason } });
            }
            let (sender, applied) = oneshot::channel();
            exit_state.enqueue(SdlWindowCommand::PointerLock(false, sender));
            return Box::pin(async move {
                let reason = match applied.await {
                    Ok(true) => InputPointerLockExitReason::Ok,
                    _ => InputPointerLockExitReason::OperationFailed,
                };
                InputPointerLockExitOutcome { reason }
            });
        }),
        request: Arc::new(
            move |target: &InputTargetHandle| -> InputPointerLockRequestFuture {
                let _held_target = &window_target;
                if target as *const InputTargetHandle as usize != window_target_address {
                    return Box::pin(async {
                        InputPointerLockRequestOutcome {
                            reason: InputPointerLockRequestReason::TargetNotFound,
                        }
                    });
                }
                if !request_state.alive.load(Ordering::Acquire) {
                    return Box::pin(async {
                        InputPointerLockRequestOutcome {
                            reason: InputPointerLockRequestReason::ApiUnavailable,
                        }
                    });
                }
                if request_state.is_alive_on_creator_thread() {
                    let reason = if sdl_apply_pointer_lock(request_state.window_address, true) {
                        InputPointerLockRequestReason::Ok
                    } else {
                        InputPointerLockRequestReason::OperationFailed
                    };
                    return Box::pin(async move { InputPointerLockRequestOutcome { reason } });
                }
                let (sender, applied) = oneshot::channel();
                request_state.enqueue(SdlWindowCommand::PointerLock(true, sender));
                return Box::pin(async move {
                    let reason = match applied.await {
                        Ok(true) => InputPointerLockRequestReason::Ok,
                        _ => InputPointerLockRequestReason::OperationFailed,
                    };
                    InputPointerLockRequestOutcome { reason }
                });
            },
        ),
    };
}

fn create_screen_capabilities(state: &Arc<ProviderState>) -> HostScreenCapabilities {
    let all_state = state.clone();
    let primary_state = state.clone();
    let cursor_state = state.clone();
    let display_mode_state = state.clone();
    return HostScreenCapabilities {
        display_mode: Some(HostScreenDisplayModeCapability {
            provider: state.provider.clone(),
            get_display_modes: Arc::new(move |screen_id, out| {
                if !display_mode_state.is_alive_on_creator_thread() {
                    return;
                }
                let displays = display_mode_state.displays.lock().unwrap();
                let Some(display) =
                    screen_index(screen_id, displays.len()).map(|index| displays[index])
                else {
                    return;
                };
                out.extend(
                    display
                        .get_fullscreen_modes()
                        .unwrap_or_default()
                        .iter()
                        .map(screen_mode_from_sdl),
                );
            }),
        }),
        query: Some(HostScreenQueryCapability {
            provider: state.provider.clone(),
            destroy: None,
            get_screens: Arc::new(move |out| {
                *out = all_state.screens.lock().unwrap().clone();
            }),
            get_primary_screen: Arc::new(move |out| {
                *out = primary_state
                    .screens
                    .lock()
                    .unwrap()
                    .iter()
                    .find(|screen| screen.is_primary)
                    .cloned()
                    .unwrap_or_else(create_screen_info);
            }),
            get_cursor_position: Arc::new(move |out: &mut Vector2| {
                let (x, y) = *cursor_state.pointer_position.lock().unwrap();
                out.x = f64::from(cursor_state.window_x.load(Ordering::Acquire)) + f64::from(x);
                out.y = f64::from(cursor_state.window_y.load(Ordering::Acquire)) + f64::from(y);
            }),
        }),
        ..HostScreenCapabilities::default()
    };
}

fn create_shell_external_capability(state: &Arc<ProviderState>) -> HostShellExternalCapability {
    let state = state.clone();
    return HostShellExternalCapability {
        open: Arc::new(move |url| {
            let reason = if state.is_alive_on_creator_thread() && sdl3::url::open_url(&url).is_ok()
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

/// Creates one SDL context, window, event pump, and selected renderer backend.
/// Creates the process's one SDL event loop on the calling thread. Windows created on it with
/// [`create_sdl_event_loop_host`] share its SDL context and event pump, each receiving only its own
/// window events. Fails while another SDL event loop or single-call host is live.
pub fn create_sdl_event_loop() -> Result<SdlEventLoop, SdlHostFailure> {
    if SDL_HOST_LIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err(failure(
            SdlHostFailureKind::Sdl,
            "another flight-host-sdl instance is already live; SDL event ownership is process-global",
        ));
    }
    let result = create_sdl_event_loop_claimed();
    if result.is_err() {
        SDL_HOST_LIVE.store(false, Ordering::Release);
    }
    return result.map(|shared| SdlEventLoop {
        shared: Rc::new(shared),
    });
}

/// Creates one window host on a shared SDL event loop. The host pumps, renders and is destroyed
/// independently of the loop's other windows.
pub fn create_sdl_event_loop_host(
    event_loop: &SdlEventLoop,
    options: &SdlHostOptions,
) -> Result<SdlHost, SdlHostFailure> {
    if event_loop.shared.created_thread != std::thread::current().id() {
        return Err(failure(
            SdlHostFailureKind::Thread,
            "SDL event-loop windows must be created on the loop's creating thread",
        ));
    }
    return create_sdl_window_host(&event_loop.shared, options);
}

// The acquire token for the context current on the creator thread; SDL resolves GL entry points
// against whichever context is current.
fn create_sdl_gl_context_token(provider: &ProviderRef) -> flight_host::GlContext {
    return flight_host::GlContext {
        provider: provider.clone(),
        handle: Arc::new(GlContextToken {
            get_proc_address: Arc::new(sdl_gl_get_proc_address),
        }),
    };
}

/// Creates a single-window SDL host that owns a private event loop: exactly
/// [`create_sdl_event_loop`] followed by one [`create_sdl_event_loop_host`].
pub fn create_sdl_host(options: &SdlHostOptions) -> Result<SdlHost, SdlHostFailure> {
    let event_loop = create_sdl_event_loop()?;
    return create_sdl_event_loop_host(&event_loop, options);
}

fn create_sdl_event_loop_claimed() -> Result<SdlEventLoopShared, SdlHostFailure> {
    let sdl = sdl3::init().map_err(|error| failure(SdlHostFailureKind::Sdl, error))?;
    let video = crate::native_power::initialize_sdl_video(&sdl)
        .map_err(|error| failure(SdlHostFailureKind::Video, error))?;
    let gamepad = sdl
        .gamepad()
        .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
    let joystick = sdl
        .joystick()
        .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
    let event_pump = sdl
        .event_pump()
        .map_err(|error| failure(SdlHostFailureKind::EventPump, error))?;
    let events = sdl
        .event()
        .map_err(|error| failure(SdlHostFailureKind::EventPump, error))?;
    // SAFETY: this private event owns no payload and never uses SDL's custom data registry.
    let type_ = unsafe { events.register_event() }
        .map_err(|error| failure(SdlHostFailureKind::EventPump, error))?;
    let sender = events.event_sender();
    let wake = flight_host_platform_native::desktop::NativeWakeSource::new(move || {
        sender
            .push_event(Event::User {
                timestamp: 0,
                window_id: 0,
                type_,
                code: 0,
                data1: std::ptr::null_mut(),
                data2: std::ptr::null_mut(),
            })
            .is_ok()
    });
    return Ok(SdlEventLoopShared {
        wake,
        wake_event: type_,
        created_thread: std::thread::current().id(),
        sdl,
        video,
        gamepad,
        joystick,
        event_pump: RefCell::new(Some(event_pump)),
        drops: RefCell::default(),
        windows: RefCell::new(Vec::new()),
    });
}

fn create_sdl_window_host(
    shared: &Rc<SdlEventLoopShared>,
    options: &SdlHostOptions,
) -> Result<SdlHost, SdlHostFailure> {
    let sdl = shared.sdl.clone();
    let video = shared.video.clone();
    let gamepad = shared.gamepad.clone();
    for mapping in &options.gamepad_mappings {
        gamepad
            .add_mapping(mapping)
            .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
    }
    let joystick = shared.joystick.clone();
    let mut gl_request_srgb = true;
    let mut gl_reset_requested = false;
    if options.render_backend == SdlHostRenderBackend::Gl {
        gl_reset_requested = configure_gl_attributes(
            &video,
            options.transparent,
            options.gl_context_options.as_ref(),
            true,
            true,
        );
    }
    let mut builder = video.window(
        &options.title,
        options.width.max(1.0) as u32,
        options.height.max(1.0) as u32,
    );
    builder.high_pixel_density().resizable();
    if !options.visible {
        builder.hidden();
    }
    if !options.frame {
        builder.borderless();
    }
    match options.render_backend {
        SdlHostRenderBackend::None => {}
        SdlHostRenderBackend::Gl => {
            builder.opengl();
        }
        SdlHostRenderBackend::Wgpu => {
            builder.metal_view();
        }
    }
    if options.transparent {
        builder.set_flags(builder.flags() | sdl3::video::WindowFlags::TRANSPARENT);
    }
    let mut window_result = build_window(&builder, options.transparent);
    if options.render_backend == SdlHostRenderBackend::Gl
        && gl_request_srgb
        && window_result
            .as_ref()
            .is_err_and(|error| error.to_string().contains("matching GLX visual"))
    {
        eprintln!(
            "flight-host-sdl OpenGL context note: the GLX display rejected an sRGB window visual; retrying with a linear default framebuffer"
        );
        gl_request_srgb = false;
        gl_reset_requested = configure_gl_attributes(
            &video,
            options.transparent,
            options.gl_context_options.as_ref(),
            gl_request_srgb,
            gl_reset_requested,
        );
        window_result = build_window(&builder, options.transparent);
    }
    if options.render_backend == SdlHostRenderBackend::Gl
        && gl_reset_requested
        && window_result.is_err()
    {
        eprintln!(
            "flight-host-sdl OpenGL context note: reset notification was refused while creating the window; retrying an ordinary core context"
        );
        gl_reset_requested = false;
        configure_gl_attributes(
            &video,
            options.transparent,
            options.gl_context_options.as_ref(),
            gl_request_srgb,
            false,
        );
        window_result = build_window(&builder, options.transparent);
    }
    if options.render_backend == SdlHostRenderBackend::Gl
        && gl_request_srgb
        && window_result
            .as_ref()
            .is_err_and(|error| error.to_string().contains("matching GLX visual"))
    {
        eprintln!(
            "flight-host-sdl OpenGL context note: the GLX display rejected an sRGB window visual; retrying with a linear default framebuffer"
        );
        gl_request_srgb = false;
        configure_gl_attributes(
            &video,
            options.transparent,
            options.gl_context_options.as_ref(),
            gl_request_srgb,
            false,
        );
        window_result = build_window(&builder, options.transparent);
    }
    let window = window_result.map_err(|error| failure(SdlHostFailureKind::Window, error))?;

    let provider: ProviderRef = Arc::new(ProviderIdentity);
    let identity: Arc<SdlSurfaceIdentity> = Arc::new(SdlSurfaceIdentity);
    let source_handle: Arc<dyn Any + Send + Sync> = identity;
    let alive = Arc::new(AtomicBool::new(true));
    let (gl_context, gl_token, get_graphics_reset_status, gpu) = match options.render_backend {
        SdlHostRenderBackend::Gl => {
            let shared = options
                .gl_share_with
                .as_ref()
                .and_then(|source| try_shared_context(&window, source));
            let sharing = shared.is_some();
            let mut context_result = shared.map_or_else(|| window.gl_create_context(), Ok);
            if context_result.is_err() && gl_reset_requested {
                eprintln!(
                    "flight-host-sdl OpenGL context note: reset notification was refused while creating the context; retrying an ordinary core context"
                );
                gl_reset_requested = false;
                configure_gl_attributes(
                    &video,
                    options.transparent,
                    options.gl_context_options.as_ref(),
                    gl_request_srgb,
                    false,
                );
                context_result = window.gl_create_context();
            }
            let context =
                context_result.map_err(|error| failure(SdlHostFailureKind::GlContext, error))?;
            window
                .gl_make_current(&context)
                .map_err(|error| failure(SdlHostFailureKind::GlContext, error))?;
            let get_graphics_reset_status = load_gl_get_graphics_reset_status();
            // SDL documents swap-interval refusal as a valid platform outcome; rendering remains usable.
            let _ = video.gl_set_swap_interval(get_sdl_gl_swap_interval(
                options.gl_context_options.as_ref(),
            ));
            let token = create_sdl_gl_context_token(&provider);
            (
                Some(Rc::new(GlOwner {
                    context,
                    window: window.clone(),
                    shared: sharing,
                })),
                Some(token),
                get_graphics_reset_status,
                None,
            )
        }
        SdlHostRenderBackend::None => (None, None, None, None),
        SdlHostRenderBackend::Wgpu => (
            None,
            None,
            None,
            Some(create_gpu_resources(
                provider.clone(),
                alive.clone(),
                &window,
                options.transparent,
            )?),
        ),
    };
    let (window_x, window_y) = window.position();
    let (logical_width, logical_height) = window.size();
    let (physical_width, physical_height) = window.size_in_pixels();
    let displays = video.displays().unwrap_or_default();
    let screens = screens_from_displays(&displays, video.get_primary_display().ok());
    let state = Arc::new(ProviderState {
        provider: provider.clone(),
        source_handle: source_handle.clone(),
        window_address: window.raw() as usize,
        backend: options.render_backend,
        alive,
        creator_thread: std::thread::current().id(),
        canvas_surfaces: Mutex::new(BTreeSet::new()),
        start: Instant::now(),
        lifecycle: AtomicU32::new(AppLifecycleState::Active as u32),
        lifecycle_notified: AtomicU32::new(AppLifecycleState::Active as u32),
        exit_code: AtomicI32::new(0),
        window_x: AtomicI32::new(window_x),
        window_y: AtomicI32::new(window_y),
        logical_width: AtomicU32::new(logical_width),
        logical_height: AtomicU32::new(logical_height),
        physical_width: AtomicU32::new(physical_width),
        physical_height: AtomicU32::new(physical_height),
        scale_factor: AtomicU32::new(window.display_scale().to_bits()),
        next_frame_handle: AtomicI32::new(1),
        frame_callbacks: Mutex::new(BTreeMap::new()),
        input: Mutex::new(InputAttachments::default()),
        modifiers: Mutex::new(Mod::NOMOD),
        pointer_position: Mutex::new((0.0, 0.0)),
        pointer_buttons: AtomicU32::new(0),
        fullscreen: AtomicBool::new(false),
        touch_ids: Mutex::new(BTreeMap::new()),
        touch_device_ids: Mutex::new(BTreeMap::new()),
        primary_touch: Mutex::new(None),
        gamepads: Mutex::new(BTreeMap::new()),
        trigger_buttons: Mutex::new(BTreeMap::new()),
        commands: Mutex::new(Vec::new()),
        keep_awake: Mutex::new(SdlKeepAwakeState::default()),
        displays: Mutex::new(displays),
        screens: Mutex::new(screens),
        close_listeners: Mutex::new(Vec::new()),
        drop_file_listeners: Mutex::new(Vec::new()),
        focus_listeners: Mutex::new(Vec::new()),
        fullscreen_listeners: Mutex::new(Vec::new()),
        lifecycle_listeners: Mutex::new(Vec::new()),
        move_listeners: Mutex::new(Vec::new()),
        resize_listeners: Mutex::new(Vec::new()),
        state_listeners: Mutex::new(Vec::new()),
        visibility_listeners: Mutex::new(Vec::new()),
        expose_listeners: Mutex::new(Vec::new()),
        attachment: Mutex::new(None),
        gl_lost: AtomicBool::new(false),
        gl_subscriptions: Mutex::new(Vec::new()),
        gpu: gpu.as_ref().map(|gpu| gpu.shared.clone()),
        gl_options: options.gl_context_options.clone(),
        gl_token: Mutex::new(gl_token),
    });
    let window_capabilities = create_window_capabilities(&state);
    let native_canvas_host = flight_host_canvas::create_native_canvas_host(None);
    let canvas_capabilities = create_canvas_capabilities(&state, &native_canvas_host);
    let app_path_capability =
        flight_host_platform_native::create_native_app_path_capability(&provider);
    let app_locale_capability = create_sdl_app_locale_capability(&provider);
    let app_loop_capability = create_app_loop_capability(&state);
    let lifecycle_capability = create_lifecycle_capability(&state);
    let power_capabilities = match video.current_video_driver() {
        "dummy" | "offscreen" => HostPowerCapabilities::default(),
        _ => create_sdl_power_capabilities(&state),
    };
    let screen_capabilities = create_screen_capabilities(&state);
    let shell_external_capability = create_shell_external_capability(&state);
    let cursor_backend: Arc<dyn CursorBackend> = Arc::new(SdlCursorBackend {
        state: state.clone(),
    });
    let input_ingress_capability = create_input_ingress_capability(&state);
    let input_cursor_position_capability = create_input_cursor_position_capability(&state);
    let input_text_input_capability = create_input_text_input_capability(&state);
    let gamepad_rumble_capability = create_gamepad_rumble_capability(&state);
    let surface_capabilities = create_surface_capabilities(&state);
    let wgpu_capabilities = create_wgpu_capabilities(&state);
    let gl_capabilities = create_gl_capabilities(&state);
    let targets = SdlWindowTargets {
        fullscreen: Arc::new(RwLock::new(allocate_entity())),
        pointer_lock: Arc::new(RwLock::new(allocate_entity())),
        resize: Arc::new(RwLock::new(allocate_entity())),
    };
    let input_drop_file_capability =
        create_input_drop_file_capability(&state, &targets.pointer_lock);
    let input_focus_capability = create_input_focus_capability(&state, &targets.pointer_lock);
    let element_fullscreen_capability = create_element_fullscreen_capability(&state, &targets);
    let pointer_lock_capability = create_pointer_lock_capability(&state, &targets);
    let input_source = InputIngressSource {
        provider: provider.clone(),
        handle: source_handle.clone(),
    };
    let native_window = NativeWindowHandle {
        provider: provider.clone(),
        handle: source_handle.clone(),
    };
    let surface = allocate_surface::<SurfaceBase>(Some(NativeSurfaceHandle {
        provider,
        handle: source_handle,
    }));
    let window_id = window.id();
    let events = Rc::new(RefCell::new(VecDeque::new()));
    shared
        .windows
        .borrow_mut()
        .push((window_id, Rc::downgrade(&events)));
    let lifecycle_watch = sdl
        .event()
        .ok()
        .map(|events| return events.add_event_watch(SdlLifecycleWatch(state.clone())));
    let native = SdlNativeState {
        event_loop: Some(shared.clone()),
        events,
        lifecycle_watch,
        window_id,
        sdl: Some(sdl),
        video: Some(video),
        gamepad: Some(gamepad),
        joystick: Some(joystick),
        gamepads: BTreeMap::new(),
        joysticks: BTreeMap::new(),
        gamepad_ids: create_sdl_gamepad_id_map(),
        cursor: None,
        gpu,
        gl_context,
        gl_request_srgb,
        gl_reset_requested,
        get_graphics_reset_status,
        window: Some(window),
    };
    let mut host = SdlHost {
        #[cfg(target_os = "linux")]
        pointer_constraint: Default::default(),
        drop_listener: None,
        theme_observer: Default::default(),
        render_target: std::cell::OnceCell::new(),
        created_thread: std::thread::current().id(),
        native,
        native_canvas_host,
        state,
        canvas_capabilities,
        window_capabilities,
        app_locale_capability,
        app_path_capability,
        app_loop_capability,
        lifecycle_capability,
        power_capabilities,
        screen_capabilities,
        shell_external_capability,
        cursor_backend,
        input_drop_file_capability,
        input_focus_capability,
        input_ingress_capability,
        input_cursor_position_capability,
        input_text_input_capability,
        gamepad_rumble_capability,
        surface_capabilities,
        wgpu_capabilities,
        gl_capabilities,
        input_source,
        native_window,
        surface,
        targets,
        element_fullscreen_capability,
        pointer_lock_capability,
        close_requested_in_pump: false,
        _not_send: PhantomData,
    };
    host.open_initial_gamepads()?;
    return Ok(host);
}

/// Default visible GL window for callers without an options record.
pub fn create_default_sdl_host_options() -> SdlHostOptions {
    return create_sdl_gl_window_options(None, 800.0, 600.0, true);
}

/// Constructs a GL window with an optional title.
pub fn create_sdl_gl_window_options(
    title: Option<&str>,
    width: f64,
    height: f64,
    visible: bool,
) -> SdlHostOptions {
    return create_sdl_host_options(
        title.unwrap_or_default(),
        width,
        height,
        visible,
        SdlHostRenderBackend::Gl,
    );
}

/// Builds the plain options record consumed by [`create_sdl_host`].
pub fn create_sdl_host_options(
    title: &str,
    width: f64,
    height: f64,
    visible: bool,
    render_backend: SdlHostRenderBackend,
) -> SdlHostOptions {
    return SdlHostOptions {
        title: title.to_string(),
        width,
        height,
        visible,
        frame: true,
        transparent: false,
        render_backend,
        gl_share_with: None,
        gl_context_options: None,
        gamepad_mappings: Vec::new(),
    };
}

/// Returns an owned reference to the host's canonical window surface.
pub fn create_sdl_host_surface(host: &SdlHost) -> SurfaceRef {
    return host.surface.clone();
}

fn create_surface_capabilities(state: &Arc<ProviderState>) -> HostSurfaceCapabilities {
    let resize_state = state.clone();
    let display_state = state.clone();
    return HostSurfaceCapabilities {
        resize: Some(HostSurfaceResizeCapability {
            provider: state.provider.clone(),
            resize: Arc::new(move |surface, width, height| {
                if resize_state.is_our_surface(surface) {
                    resize_state.set_physical_size(width.max(0.0) as u32, height.max(0.0) as u32);
                }
            }),
        }),
        display: Some(HostSurfaceDisplayCapability {
            provider: state.provider.clone(),
            set_display_size: Arc::new(move |surface, width, height| {
                if display_state.is_our_surface(surface) {
                    display_state.enqueue(SdlWindowCommand::SetSize(
                        width.max(1.0) as u32,
                        height.max(1.0) as u32,
                    ));
                }
            }),
        }),
    };
}

fn create_wgpu_capabilities(state: &Arc<ProviderState>) -> HostWgpuCapabilities {
    let Some(gpu) = &state.gpu else {
        return HostWgpuCapabilities::default();
    };
    let create_state = state.clone();
    let acquire_state = state.clone();
    let attach_state = state.clone();
    let support_state = state.clone();
    let device = gpu.device.clone();
    let context = gpu.context.clone();
    let format = gpu.format;
    return HostWgpuCapabilities {
        context: Some(HostWgpuCapability {
            provider: state.provider.clone(),
            create: Arc::new(move |_window, width, height| {
                if !create_state.alive.load(Ordering::Acquire) {
                    return None;
                }
                create_state.set_physical_size(width.max(0.0) as u32, height.max(0.0) as u32);
                Some(NativeSurfaceHandle {
                    provider: create_state.provider.clone(),
                    handle: create_state.source_handle.clone(),
                })
            }),
            acquire: Arc::new(move |surface, options: &WgpuHostAcquisitionOptions| {
                let result = if !acquire_state.alive.load(Ordering::Acquire)
                    || acquire_state
                        .gpu
                        .as_ref()
                        .and_then(|gpu| gpu.owner.upgrade())
                        .is_none()
                    || !acquire_state.is_our_surface(surface)
                    || options
                        .format
                        .as_ref()
                        .is_some_and(|requested| get_wgpu_texture_format(requested) != Some(format))
                {
                    Err(flight_entity::FlightError {
                        kind: flight_entity::FlightErrorKind::NotSupportedError,
                        message: "the surface, format, or live backend does not belong to this SDL wgpu host".to_string(),
                    })
                } else {
                    let mut acquisition = create_wgpu_host_acquisition();
                    acquisition.context = context.clone();
                    acquisition.device = device.clone();
                    acquisition.format = get_wgpu_texture_format_name(format).to_string();
                    acquisition.ownership = WgpuHostAcquisitionOwnership::Flight;
                    acquisition.surface = live_presentation_surface(acquire_state.clone());
                    Ok(acquisition)
                };
                let future: WgpuProviderFuture<WgpuHostAcquisition> =
                    Box::pin(async move { result });
                future
            }),
            attach_surface: Arc::new(move |surface, attachment: &WgpuSurfaceAttachment| {
                let gpu = attach_state.gpu.as_ref()?;
                if !attach_state.is_alive_on_creator_thread()
                    || gpu.owner.upgrade().is_none()
                    || !attach_state.is_our_surface(surface)
                    || !Arc::ptr_eq(&attachment.device.provider, &attach_state.provider)
                    || !Arc::ptr_eq(&attachment.device.handle, &gpu.device.handle)
                    || get_wgpu_texture_format(&attachment.format) != Some(gpu.format)
                {
                    return None;
                }
                if !attach_state.configure_wgpu_alpha_mode(attachment.alpha_mode) {
                    return None;
                }
                Some(WgpuSurfaceAttachResult {
                    context: gpu.context.clone(),
                    surface: live_presentation_surface(attach_state.clone()),
                })
            }),
            is_supported: Arc::new(move || {
                support_state.alive.load(Ordering::Acquire)
                    && support_state
                        .gpu
                        .as_ref()
                        .and_then(|gpu| gpu.owner.upgrade())
                        .is_some()
            }),
            release: Arc::new(|_acquisition| {}),
        }),
    };
}

fn create_window_capabilities(state: &Arc<ProviderState>) -> HostWindowCapabilities {
    let provider = state.provider.clone();
    let appearance_state = state.clone();
    let frame_state = state.clone();
    let icon_state = state.clone();
    let appearance = HostWindowAppearanceCapability {
        provider: provider.clone(),
        set_frame: Some(Arc::new(move |_window, frame| {
            frame_state.enqueue(SdlWindowCommand::SetFrame(frame));
        })),
        set_icon: None,
        set_icon_pixels: Some(Arc::new(move |_window, width, height, pixels| {
            let Some(length) = width
                .checked_mul(height)
                .and_then(|pixels| pixels.checked_mul(4))
                .and_then(|bytes| usize::try_from(bytes).ok())
            else {
                return;
            };
            if width == 0 || height == 0 || pixels.len() != length {
                return;
            }
            icon_state.enqueue(SdlWindowCommand::SetIcon {
                width,
                height,
                pixels: pixels.to_vec(),
            });
        })),
        set_opacity: Some(Arc::new({
            let state = state.clone();
            move |_window, opacity| state.enqueue(SdlWindowCommand::SetOpacity(opacity))
        })),
        set_title: Arc::new(move |_window, title| {
            appearance_state.enqueue(SdlWindowCommand::SetTitle(title.to_string()));
        }),
    };

    let attach_state = state.clone();
    let attach = HostWindowAttachCapability {
        provider: provider.clone(),
        // The host has exactly one native window, so it attaches only its own handle; a handle
        // from another provider, or any other handle, is refused. Adopting a native window that
        // something else created is not supported. One app window holds the attachment at a time:
        // attaching it again with the same ownership is accepted, any other attempt is refused.
        attach: Arc::new(
            move |win: &Ref<AppWindow>,
                  handle: &NativeWindowHandle,
                  ownership: WindowAttachmentOwnership| {
                let state = &attach_state;
                if !state.alive.load(Ordering::Acquire)
                    || !std::ptr::addr_eq(
                        Arc::as_ptr(&handle.provider),
                        Arc::as_ptr(&state.provider),
                    )
                    || !std::ptr::addr_eq(
                        Arc::as_ptr(&handle.handle),
                        Arc::as_ptr(&state.source_handle),
                    )
                {
                    return false;
                }
                let mut attachment = state.attachment.lock().unwrap();
                if let Some((attached, held)) = attachment.as_ref()
                    && let Some(attached) = attached.upgrade()
                {
                    return Arc::ptr_eq(&attached, win) && *held == ownership;
                }
                *attachment = Some((Arc::downgrade(win), ownership));
                return true;
            },
        ),
    };

    let flash_state = state.clone();
    let request_state = state.clone();
    let attention = HostWindowAttentionCapability {
        provider: provider.clone(),
        flash_window_frame: Some(Arc::new(move |_window| {
            flash_state.enqueue(SdlWindowCommand::Attention(FlashOperation::Briefly));
        })),
        request_attention: Arc::new(move |_window, attention| {
            request_state.enqueue(SdlWindowCommand::Attention(if attention {
                FlashOperation::UntilFocused
            } else {
                FlashOperation::Cancel
            }));
        }),
    };

    let focus_state = state.clone();
    let focus = HostWindowFocusCapability {
        is_focused: Some(Arc::new({
            let state = state.clone();
            move |_win| state.window_flag(sdl3::sys::video::SDL_WINDOW_INPUT_FOCUS)
        })),
        provider: provider.clone(),
        focus: Arc::new(move |_window| focus_state.enqueue(SdlWindowCommand::Focus)),
    };

    let exclusive_fullscreen_state = state.clone();
    let fullscreen_state = state.clone();
    let fullscreen = HostWindowFullscreenCapability {
        is_fullscreen: Some(Arc::new({
            let state = state.clone();
            move |_win| state.window_flag(sdl3::sys::video::SDL_WINDOW_FULLSCREEN)
        })),
        provider: provider.clone(),
        set_exclusive_fullscreen: Some(Arc::new(move |_window, screen_id, mode| {
            set_sdl_exclusive_fullscreen(&exclusive_fullscreen_state, screen_id, mode)
        })),
        set_fullscreen: Arc::new(move |_window, enabled| {
            if fullscreen_state.is_alive_on_creator_thread() {
                fullscreen_state.apply_fullscreen(enabled);
            } else {
                fullscreen_state.enqueue(SdlWindowCommand::Fullscreen(enabled));
            }
        }),
    };

    let bounds_state = state.clone();
    let center_state = state.clone();
    let position_state = state.clone();
    let size_state = state.clone();
    let geometry = HostWindowGeometryCapability {
        get_screen_id: Some(Arc::new({
            let state = state.clone();
            move |_win| state.current_screen_id()
        })),
        provider: provider.clone(),
        center: Some(Arc::new(move |_window| {
            center_state.enqueue(SdlWindowCommand::Center)
        })),
        get_bounds: Arc::new(move |out: &mut WindowBounds, _window| {
            out.x = bounds_state.window_x.load(Ordering::Acquire) as f32;
            out.y = bounds_state.window_y.load(Ordering::Acquire) as f32;
            out.width = bounds_state.logical_width() as f32;
            out.height = bounds_state.logical_height() as f32;
        }),
        set_position: Arc::new(move |_window, x, y| {
            position_state.enqueue(SdlWindowCommand::Position(x as i32, y as i32));
        }),
        set_size: Arc::new(move |_window, width, height| {
            size_state.enqueue(SdlWindowCommand::SetSize(
                width.max(1.0) as u32,
                height.max(1.0) as u32,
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
        // Closing the attached app window detaches it; a host-owned native window then stays open
        // for its owner, while a Flight-owned one, or any unattached window, closes.
        close: Arc::new(move |window| {
            if close_state.detach_window(window) != Some(WindowAttachmentOwnership::Host) {
                close_state.enqueue(SdlWindowCommand::Close);
            }
        }),
        open: Arc::new(move |window, options: &WindowOptions| {
            let window = window.read().unwrap();
            open_state.enqueue(SdlWindowCommand::Configure {
                title: window.title.clone(),
                width: window.width,
                height: window.height,
                position: if options.x.is_some() || options.y.is_some() {
                    Some((window.x as i32, window.y as i32))
                } else {
                    None
                },
                resizable: window.resizable,
                frame: window.frame,
                fullscreen: window.fullscreen,
                minimized: window.minimized,
                maximized: window.maximized,
                visible: window.visible,
            });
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

    let maximum_state = state.clone();
    let minimum_state = state.clone();
    let resizable_state = state.clone();
    let size_constraints = HostWindowSizeConstraintsCapability {
        provider: provider.clone(),
        set_maximum_size: Arc::new(move |_window, width, height| {
            maximum_state.enqueue(SdlWindowCommand::SetMaximumSize(
                width.max(1.0) as u32,
                height.max(1.0) as u32,
            ));
        }),
        set_minimum_size: Arc::new(move |_window, width, height| {
            minimum_state.enqueue(SdlWindowCommand::SetMinimumSize(
                width.max(1.0) as u32,
                height.max(1.0) as u32,
            ));
        }),
        set_resizable: Some(Arc::new(move |_window, value| {
            resizable_state.enqueue(SdlWindowCommand::SetResizable(value));
        })),
    };

    let maximize_state = state.clone();
    let minimize_state = state.clone();
    let restore_state = state.clone();
    let window_state = HostWindowStateCapability {
        is_minimized: Some(Arc::new({
            let state = state.clone();
            move |_win| state.window_flag(sdl3::sys::video::SDL_WINDOW_MINIMIZED)
        })),
        is_maximized: Some(Arc::new({
            let state = state.clone();
            move |_win| state.window_flag(sdl3::sys::video::SDL_WINDOW_MAXIMIZED)
        })),
        provider: provider.clone(),
        maximize: Arc::new(move |_window| maximize_state.enqueue(SdlWindowCommand::Maximize)),
        minimize: Arc::new(move |_window| minimize_state.enqueue(SdlWindowCommand::Minimize)),
        restore: Arc::new(move |_window| restore_state.enqueue(SdlWindowCommand::Restore)),
        subscribe_state: Some(Arc::new({
            let state = state.clone();
            move |callback: WindowStateListener| {
                let (listener, release) = active_listener(callback);
                state.state_listeners.lock().unwrap().push(listener);
                release
            }
        })),
    };

    let hide_state = state.clone();
    let show_state = state.clone();
    let visibility = HostWindowVisibilityCapability {
        provider: provider.clone(),
        hide: Arc::new(move |_window| hide_state.enqueue(SdlWindowCommand::Hide)),
        show: Arc::new(move |_window| show_state.enqueue(SdlWindowCommand::Show)),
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

    let z_state = state.clone();
    let z_order = HostWindowZOrderCapability {
        provider,
        set_always_on_top: Arc::new(move |_window, enabled| {
            z_state.enqueue(SdlWindowCommand::AlwaysOnTop(enabled));
        }),
    };

    return HostWindowCapabilities {
        appearance: Some(appearance),
        attach: Some(attach),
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

fn dispatch_expose_listeners(state: &ProviderState) {
    for listener in state.expose_listeners.lock().unwrap().clone() {
        if listener.active.load(Ordering::Acquire) {
            (listener.callback)();
        }
    }
}

fn dispatch_visibility_listeners(state: &ProviderState, visible: bool) {
    for listener in state.visibility_listeners.lock().unwrap().clone() {
        if listener.active.load(Ordering::Acquire) {
            (listener.callback)(visible);
        }
    }
}

fn dispatch_state_listeners(state: &ProviderState, minimized: bool, maximized: bool) {
    for listener in state.state_listeners.lock().unwrap().clone() {
        if listener.active.load(Ordering::Acquire) {
            (listener.callback)(minimized, maximized);
        }
    }
}

fn attach_input(state: Arc<ProviderState>, kind: InputAttachmentKind) -> InputIngressAttach {
    return Arc::new(move |source, sink, _options| {
        if !state.is_our_source(source) {
            return Arc::new(|| {});
        }
        let attachment = Arc::new(InputAttachment {
            active: AtomicBool::new(true),
            sink: sink.clone(),
        });
        let start_text_input = {
            let mut input = state.input.lock().unwrap();
            let start = kind == InputAttachmentKind::Text && !input.has_active(kind);
            input.list_mut(kind).push(attachment.clone());
            start
        };
        if start_text_input {
            state.enqueue(SdlWindowCommand::TextInput(true));
        }
        if kind == InputAttachmentKind::Gamepad && (sink.is_enabled)() {
            for data in state.gamepads.lock().unwrap().values() {
                (sink.gamepad_connect)(data);
            }
        }
        let release_state = state.clone();
        return Arc::new(move || {
            if !attachment.active.swap(false, Ordering::AcqRel) {
                return;
            }
            if kind == InputAttachmentKind::Text
                && !release_state.input.lock().unwrap().has_active(kind)
            {
                release_state.enqueue(SdlWindowCommand::TextInput(false));
            }
        });
    });
}

fn configure_gl_attributes(
    video: &VideoSubsystem,
    transparent: bool,
    options: Option<&GlContextOptions>,
    request_srgb: bool,
    request_reset_notification: bool,
) -> bool {
    let attributes = options.and_then(|options| options.context_attributes.as_ref());
    let antialias = options
        .and_then(|options| options.antialias)
        .or_else(|| attributes.and_then(|attributes| attributes.antialias))
        .unwrap_or(false);
    let alpha = transparent
        || attributes
            .and_then(|attributes| attributes.alpha)
            .unwrap_or(false);
    let depth = attributes
        .and_then(|attributes| attributes.depth)
        .unwrap_or(true);
    let stencil = attributes
        .and_then(|attributes| attributes.stencil)
        .unwrap_or(false);
    let accelerated = attributes
        .and_then(|attributes| attributes.fail_if_major_performance_caveat)
        .unwrap_or(false);
    let gl = video.gl_attr();
    gl.reset();
    gl.set_context_profile(GLProfile::Core);
    #[cfg(target_os = "macos")]
    {
        gl.set_context_version(4, 1);
    }
    #[cfg(not(target_os = "macos"))]
    gl.set_context_version(3, 3);
    gl.set_red_size(8);
    gl.set_green_size(8);
    gl.set_blue_size(8);
    gl.set_alpha_size(if alpha { 8 } else { 0 });
    gl.set_depth_size(if depth { 24 } else { 0 });
    gl.set_stencil_size(if stencil { 8 } else { 0 });
    gl.set_double_buffer(true);
    gl.set_framebuffer_srgb_compatible(request_srgb);
    if accelerated {
        gl.set_accelerated_visual(true);
    }
    gl.set_multisample_buffers(u8::from(antialias));
    gl.set_multisample_samples(if antialias { 4 } else { 0 });

    let mut context_flags = 0;
    #[cfg(target_os = "macos")]
    {
        context_flags |= sdl3::sys::video::SDL_GLContextFlag::FORWARD_COMPATIBLE_FLAG.0;
    }
    if request_reset_notification {
        context_flags |= sdl3::sys::video::SDL_GLContextFlag::ROBUST_ACCESS_FLAG.0;
    }
    let reset_notification = if request_reset_notification {
        sdl3::sys::video::SDL_GLContextResetNotification::LOSE_CONTEXT.0
    } else {
        sdl3::sys::video::SDL_GLContextResetNotification::NO_NOTIFICATION.0
    };
    // SDL can reject robustness on a platform that still supports an ordinary core context. Treat
    // the reset notification as optional and restore the baseline flags instead of making host
    // creation fail (the safe wrappers panic when an attribute is refused).
    let flags_applied = unsafe {
        sdl3::sys::video::SDL_GL_SetAttribute(
            sdl3::sys::video::SDL_GLAttr::CONTEXT_FLAGS,
            context_flags,
        )
    };
    let notification_applied = unsafe {
        sdl3::sys::video::SDL_GL_SetAttribute(
            sdl3::sys::video::SDL_GLAttr::CONTEXT_RESET_NOTIFICATION,
            reset_notification,
        )
    };
    if request_reset_notification && (!flags_applied || !notification_applied) {
        context_flags &= !sdl3::sys::video::SDL_GLContextFlag::ROBUST_ACCESS_FLAG.0;
        unsafe {
            let _ = sdl3::sys::video::SDL_GL_SetAttribute(
                sdl3::sys::video::SDL_GLAttr::CONTEXT_FLAGS,
                context_flags,
            );
            let _ = sdl3::sys::video::SDL_GL_SetAttribute(
                sdl3::sys::video::SDL_GLAttr::CONTEXT_RESET_NOTIFICATION,
                sdl3::sys::video::SDL_GLContextResetNotification::NO_NOTIFICATION.0,
            );
        }
        return false;
    }
    return request_reset_notification;
}

/// Releases the caller's hold on a shared SDL event loop on its creating thread. Windows created on
/// it keep working: SDL's context and event pump end only when the loop and every one of its
/// windows are gone, and no further window can be created after this.
pub fn destroy_sdl_event_loop(event_loop: SdlEventLoop) -> Result<(), SdlHostFailure> {
    if event_loop.shared.created_thread != std::thread::current().id() {
        return Err(failure(
            SdlHostFailureKind::Thread,
            "the SDL event loop must be destroyed on its creating thread",
        ));
    }
    drop(event_loop);
    return Ok(());
}

/// Ends the host's lifetime on the creator thread.
pub fn destroy_sdl_host(mut host: SdlHost) -> Result<(), SdlHostFailure> {
    require_creator_thread(&host)?;
    host.shutdown();
    drop(host);
    return Ok(());
}

fn display_to_screen(display: &Display, primary: bool, index: usize) -> Option<ScreenInfo> {
    let bounds = display.get_bounds().ok()?;
    let work = display.get_usable_bounds().unwrap_or(bounds);
    let scale = f64::from(display.get_content_scale().unwrap_or(1.0).max(f32::EPSILON));
    let mut screen = create_screen_info();
    screen.id = index as f64 + 1.0;
    screen.x = f64::from(bounds.x()) / scale;
    screen.y = f64::from(bounds.y()) / scale;
    screen.width = f64::from(bounds.width()) / scale;
    screen.height = f64::from(bounds.height()) / scale;
    screen.work_width = f64::from(work.width()) / scale;
    screen.work_height = f64::from(work.height()) / scale;
    screen.scale_factor = scale;
    screen.is_primary = primary;
    screen.physical_width = f64::from(bounds.width());
    screen.physical_height = f64::from(bounds.height());
    screen.label = display.get_name().unwrap_or_default();
    return Some(screen);
}

fn screen_index(screen_id: f64, display_count: usize) -> Option<usize> {
    if !screen_id.is_finite() || screen_id < 1.0 || screen_id.fract() != 0.0 {
        return None;
    }
    let index = screen_id as usize - 1;
    return (index < display_count).then_some(index);
}

fn screen_mode_from_sdl(mode: &DisplayMode) -> ScreenMode {
    let mut out = create_screen_mode();
    out.width = f64::from(mode.w);
    out.height = f64::from(mode.h);
    out.refresh_rate = f64::from(mode.refresh_rate);
    out.color_depth = f64::from(mode.format.bits_per_pixel());
    out.pixel_format = format!("{:?}", mode.format);
    return out;
}

fn screen_mode_matches_sdl(requested: &ScreenMode, mode: &DisplayMode) -> bool {
    let candidate = screen_mode_from_sdl(mode);
    return candidate.width == requested.width
        && candidate.height == requested.height
        && candidate.refresh_rate == requested.refresh_rate
        && candidate.color_depth == requested.color_depth
        && candidate.pixel_format == requested.pixel_format;
}

fn set_sdl_exclusive_fullscreen(
    state: &ProviderState,
    screen_id: f64,
    requested: &ScreenMode,
) -> bool {
    if !state.is_alive_on_creator_thread() {
        return false;
    }
    let displays = state.displays.lock().unwrap();
    let Some(display) = screen_index(screen_id, displays.len()).map(|index| displays[index]) else {
        return false;
    };
    let Some(mode) = display
        .get_fullscreen_modes()
        .unwrap_or_default()
        .into_iter()
        .find(|mode| screen_mode_matches_sdl(requested, mode))
    else {
        return false;
    };
    let window = state.window_address as *mut sdl3::sys::video::SDL_Window;
    let mode = mode.to_ll();
    // SAFETY: the host calls this only on the creator thread while its SDL window is live. The
    // display mode is an SDL-owned mode copied from that display's current mode list.
    let applied = unsafe {
        sdl3::sys::video::SDL_SetWindowFullscreenMode(window, &mode)
            && sdl3::sys::video::SDL_SetWindowFullscreen(window, true)
    };
    if !applied {
        // SAFETY: same live creator-thread window as above; NULL restores borderless fullscreen.
        unsafe {
            let _ = sdl3::sys::video::SDL_SetWindowFullscreenMode(window, std::ptr::null());
        }
        return false;
    }
    // SAFETY: waits for the already accepted creator-thread window transition.
    unsafe {
        let _ = sdl3::sys::video::SDL_SyncWindow(window);
    }
    state.set_fullscreen(true);
    return true;
}

/// Describes reset polling for the live context without consuming a pending reset.
pub fn explain_sdl_host_gl_reset_detection(host: &SdlHost) -> &'static str {
    if host.native.gl_context.is_none() {
        return "Reset detection unavailable: no live SDL GL context";
    }
    if host.native.get_graphics_reset_status.is_some() {
        return "GL reset detection enabled during presentation";
    }
    if !host.native.gl_reset_requested {
        return "Reset detection unavailable: SDL fell back to an ordinary context";
    }
    return "Reset detection unavailable: GL did not confirm lose-context notification with a usable reset status function";
}

/// Produces a stable creation/run diagnostic without ambient SDL last-error state.
pub fn explain_sdl_host_failure(failure: &SdlHostFailure) -> String {
    let stage = match failure.kind {
        SdlHostFailureKind::Adapter => "GPU adapter selection",
        SdlHostFailureKind::Device => "GPU device creation",
        SdlHostFailureKind::EventPump => "SDL event-pump creation",
        SdlHostFailureKind::Gamepad => "SDL gamepad initialization",
        SdlHostFailureKind::GlContext => "SDL OpenGL context",
        SdlHostFailureKind::RawHandle => "SDL raw-window-handle extraction",
        SdlHostFailureKind::RunLoop => "SDL blocking run loop",
        SdlHostFailureKind::Sdl => "SDL process initialization",
        SdlHostFailureKind::Surface => "wgpu presentation-surface creation",
        SdlHostFailureKind::Thread => "host thread contract",
        SdlHostFailureKind::Video => "SDL video initialization",
        SdlHostFailureKind::Window => "SDL native window creation",
    };
    return format!("flight-host-sdl {stage} failed: {}", failure.message);
}

/// Explains whether the SDL polling loop remains live.
pub fn explain_sdl_pump_status(status: SdlPumpStatus) -> &'static str {
    return match status {
        SdlPumpStatus::Continue => "the SDL host is alive",
        SdlPumpStatus::Exit(_) => "the SDL host event loop exited",
    };
}

fn failure(kind: SdlHostFailureKind, message: impl ToString) -> SdlHostFailure {
    return SdlHostFailure {
        kind,
        message: message.to_string(),
    };
}

/// Drops the current GL context for a deterministic loss test. The window remains live.
/// Repeating the call while lost sends no duplicate notification. To resume rendering,
/// call [`restore_sdl_host_gl_context`] and rebuild resources from the replacement token.
pub fn force_sdl_host_gl_context_loss(host: &mut SdlHost) -> Result<(), SdlHostFailure> {
    require_creator_thread(host)?;
    if host.state.backend != SdlHostRenderBackend::Gl {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "this SDL host has no GL context",
        ));
    }
    if !host.state.alive.load(Ordering::Acquire) {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL host is no longer live",
        ));
    }
    let (Some(_window), Some(video)) = (host.native.window.as_ref(), host.native.video.as_ref())
    else {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL window is no longer live",
        ));
    };
    notify_sdl_host_gl_context_lost(&host.state);
    if host
        .native
        .gl_context
        .as_ref()
        .is_some_and(|owner| owner.context.is_current())
    {
        let _ = video.gl_release_current_context();
    }
    host.native.get_graphics_reset_status = None;
    host.native.gl_context.take();
    host.state.gl_token.lock().unwrap().take();
    return Ok(());
}

// A desynchronized context presents immediately; every other context waits for vertical sync.
fn get_sdl_gl_swap_interval(options: Option<&GlContextOptions>) -> SwapInterval {
    let desynchronized = options
        .and_then(|options| options.context_attributes.as_ref())
        .and_then(|attributes| attributes.desynchronized)
        .unwrap_or(false);
    return if desynchronized {
        SwapInterval::Immediate
    } else {
        SwapInterval::VSync
    };
}

/// Borrows the frame scheduling capability.
pub fn get_sdl_host_app_loop_capability(host: &SdlHost) -> &HostAppLoopCapability {
    return &host.app_loop_capability;
}

/// Borrows the native preferred-locale capability discovered by SDL.
pub fn get_sdl_host_app_locale_capability(host: &SdlHost) -> &HostAppLocaleCapability {
    return &host.app_locale_capability;
}

/// Borrows the executable, application and per-user directory snapshot.
pub fn get_sdl_host_app_path_capability(host: &SdlHost) -> &HostAppPathCapability {
    return &host.app_path_capability;
}

/// Borrows the aggregate Canvas 2D capability group.
pub fn get_sdl_host_canvas_capabilities(host: &SdlHost) -> &HostCanvasCapabilities {
    return &host.canvas_capabilities;
}

/// Borrows the host-owned Canvas surface lifecycle capability.
pub fn get_sdl_host_canvas_capability(host: &SdlHost) -> Option<&HostCanvasCapability> {
    return host.canvas_capabilities.context.as_ref();
}

/// Borrows the system-cursor backend used by an interaction manager for this window.
pub fn get_sdl_host_cursor_backend(host: &SdlHost) -> &Arc<dyn CursorBackend> {
    return &host.cursor_backend;
}

/// Borrows the platform display handle of the host's native window, as raw-window-handle defines it.
/// The handle is a borrowed value: SDL owns the window, the borrow cannot outlive the host, and it is
/// only valid on the host's creating thread. A call from another thread, or after the native window
/// is released, returns `HandleError::Unavailable`.
pub fn get_sdl_host_display_handle(host: &SdlHost) -> Result<DisplayHandle<'_>, HandleError> {
    if host.created_thread != std::thread::current().id() {
        return Err(HandleError::Unavailable);
    }
    let window = host
        .native
        .window
        .as_ref()
        .ok_or(HandleError::Unavailable)?;
    if host.state.lifecycle() == AppLifecycleState::Background {
        return Err(HandleError::Unavailable);
    }
    return sdl_display_handle(window);
}

/// Borrows the element fullscreen capability. It accepts only the host window's own target from
/// [`get_sdl_host_fullscreen_target`] and settles once a pump has applied the change.
pub fn get_sdl_host_element_fullscreen_capability(
    host: &SdlHost,
) -> &HostElementFullscreenCapability {
    return &host.element_fullscreen_capability;
}

/// Borrows the provider-bound fullscreen target that names the host window.
pub fn get_sdl_host_fullscreen_target(host: &SdlHost) -> &Ref<FullscreenTargetHandle> {
    return &host.targets.fullscreen;
}

/// Borrows the aggregate GL capability group.
pub fn get_sdl_host_gl_capabilities(host: &SdlHost) -> &HostGlCapabilities {
    return &host.gl_capabilities;
}

/// Borrows the selected GL context capability, when this is a GL host.
pub fn get_sdl_host_gl_capability(host: &SdlHost) -> Option<&HostGlCapability> {
    return host.gl_capabilities.context.as_ref();
}

/// Borrows file-drop events for the host window's input target.
pub fn get_sdl_host_input_drop_file_capability(host: &SdlHost) -> &HostInputDropFileCapability {
    return &host.input_drop_file_capability;
}

/// Borrows focus and blur events for the host window's input target.
pub fn get_sdl_host_input_focus_capability(host: &SdlHost) -> &HostInputFocusCapability {
    return &host.input_focus_capability;
}

/// Borrows keyboard, pointer, wheel, text, touch, and gamepad ingress.
pub fn get_sdl_host_input_ingress_capability(host: &SdlHost) -> &HostInputIngressCapability {
    return &host.input_ingress_capability;
}

/// Borrows window-relative logical cursor placement for the host's own input source.
pub fn get_sdl_host_input_cursor_position_capability(
    host: &SdlHost,
) -> &HostInputCursorPositionCapability {
    return &host.input_cursor_position_capability;
}

/// Borrows dual-motor rumble commands for the host's connected standard or raw gamepads.
pub fn get_sdl_host_gamepad_rumble_capability(host: &SdlHost) -> &HostInputGamepadRumbleCapability {
    return &host.gamepad_rumble_capability;
}

/// Borrows the pointer-lock capability, backed by SDL relative mouse mode on the host window. It
/// accepts only the target from [`get_sdl_host_pointer_lock_target`]. Called on the creator thread
/// the change is applied in the call and the returned future is already settled; from another
/// thread it settles once a pump has applied the change.
pub fn get_sdl_host_input_pointer_lock_capability(
    host: &SdlHost,
) -> &HostInputPointerLockCapability {
    return &host.pointer_lock_capability;
}

/// Borrows the host-owned input source used with SDK attach functions.
pub fn get_sdl_host_input_source(host: &SdlHost) -> &InputIngressSource {
    return &host.input_source;
}

/// Borrows native composition-window placement for the host's own input source.
pub fn get_sdl_host_input_text_input_capability(host: &SdlHost) -> &HostInputTextInputCapability {
    return &host.input_text_input_capability;
}

/// Borrows the application lifecycle capability.
pub fn get_sdl_host_lifecycle_capability(host: &SdlHost) -> &HostLifecycleCapability {
    return &host.lifecycle_capability;
}

/// Borrows the opaque native window identity.
pub fn get_sdl_host_native_window(host: &SdlHost) -> &NativeWindowHandle {
    return &host.native_window;
}

/// Borrows the host's power capabilities. Display sleep inhibition is available on SDL video drivers
/// with a physical display and must be released before the host destroys video.
pub fn get_sdl_host_power_capabilities(host: &SdlHost) -> &HostPowerCapabilities {
    return &host.power_capabilities;
}

/// Borrows the display keep-awake slot when the SDL video driver provides it.
pub fn get_sdl_host_power_keep_awake_capability(
    host: &SdlHost,
) -> Option<&HostPowerKeepAwakeCapability> {
    return host.power_capabilities.keep_awake.as_ref();
}

/// Borrows the provider-bound input target that names the host window for pointer lock.
pub fn get_sdl_host_pointer_lock_target(host: &SdlHost) -> &Ref<InputTargetHandle> {
    return &host.targets.pointer_lock;
}

/// Borrows the monitor/screen capability group.
pub fn get_sdl_host_screen_capabilities(host: &SdlHost) -> &HostScreenCapabilities {
    return &host.screen_capabilities;
}

/// Borrows the filled native display-mode enumeration capability.
pub fn get_sdl_host_screen_display_mode_capability(
    host: &SdlHost,
) -> Option<&HostScreenDisplayModeCapability> {
    return host.screen_capabilities.display_mode.as_ref();
}

/// Borrows the filled monitor and cursor query capability.
pub fn get_sdl_host_screen_query_capability(host: &SdlHost) -> Option<&HostScreenQueryCapability> {
    return host.screen_capabilities.query.as_ref();
}

/// Borrows the native external-URL capability.
pub fn get_sdl_host_shell_external_capability(host: &SdlHost) -> &HostShellExternalCapability {
    return &host.shell_external_capability;
}

/// Borrows logical/backing surface resize capabilities.
pub fn get_sdl_host_surface_capabilities(host: &SdlHost) -> &HostSurfaceCapabilities {
    return &host.surface_capabilities;
}

/// Borrows the filled logical display-size capability.
pub fn get_sdl_host_surface_display_capability(
    host: &SdlHost,
) -> Option<&HostSurfaceDisplayCapability> {
    return host.surface_capabilities.display.as_ref();
}

/// Borrows the filled backing-size reconfiguration capability.
pub fn get_sdl_host_surface_resize_capability(
    host: &SdlHost,
) -> Option<&HostSurfaceResizeCapability> {
    return host.surface_capabilities.resize.as_ref();
}

/// Borrows the aggregate wgpu capability group.
pub fn get_sdl_host_wgpu_capabilities(host: &SdlHost) -> &HostWgpuCapabilities {
    return &host.wgpu_capabilities;
}

/// Borrows this window's canonical screen target, configured for its presentation format.
/// The host releases its GPU storage before shutting down the native window.
pub fn get_sdl_host_render_target(host: &SdlHost) -> Option<&flight_render_wgpu::WgpuRenderTarget> {
    use flight_render_wgpu::{
        WgpuRenderTarget, WgpuScreenRenderTargetOptions, create_wgpu_screen_render_target,
    };
    require_creator_thread(host).ok()?;
    if host.state.backend == SdlHostRenderBackend::None {
        flight_host_platform_native::desktop::DesktopFeature::warn_no_presentation();
        return None;
    }
    let capability = get_sdl_host_wgpu_capability(host)?;
    let device = get_sdl_host_wgpu_device(host)?;
    let format = get_sdl_host_wgpu_format(host)?;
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

/// Borrows the selected wgpu capability, when this is a wgpu host.
pub fn get_sdl_host_wgpu_capability(host: &SdlHost) -> Option<&HostWgpuCapability> {
    return host.wgpu_capabilities.context.as_ref();
}

/// Borrows the host-owned wgpu device, when this is a wgpu host.
pub fn get_sdl_host_wgpu_device(host: &SdlHost) -> Option<&WgpuDevice> {
    return host.state.gpu.as_ref().map(|gpu| &gpu.device);
}

/// Returns the configured native presentation format of an SDL WGPU host.
pub fn get_sdl_host_wgpu_format(host: &SdlHost) -> Option<wgpu::TextureFormat> {
    return host.state.gpu.as_ref().map(|gpu| gpu.format);
}

/// Borrows the filled window appearance capability.
pub fn get_sdl_host_window_appearance_capability(
    host: &SdlHost,
) -> Option<&HostWindowAppearanceCapability> {
    return host.window_capabilities.appearance.as_ref();
}

/// Borrows the window attach capability. It binds an app window to this host's own native window
/// from [`get_sdl_host_native_window`] and refuses any other handle.
pub fn get_sdl_host_window_attach_capability(
    host: &SdlHost,
) -> Option<&HostWindowAttachCapability> {
    return host.window_capabilities.attach.as_ref();
}

/// Borrows the filled window attention capability.
pub fn get_sdl_host_window_attention_capability(
    host: &SdlHost,
) -> Option<&HostWindowAttentionCapability> {
    return host.window_capabilities.attention.as_ref();
}

/// Borrows the filled window capability group.
pub fn get_sdl_host_window_capabilities(host: &SdlHost) -> &HostWindowCapabilities {
    return &host.window_capabilities;
}

/// Borrows the filled window focus capability.
pub fn get_sdl_host_window_focus_capability(host: &SdlHost) -> Option<&HostWindowFocusCapability> {
    return host.window_capabilities.focus.as_ref();
}

/// Borrows the filled window fullscreen capability.
pub fn get_sdl_host_window_fullscreen_capability(
    host: &SdlHost,
) -> Option<&HostWindowFullscreenCapability> {
    return host.window_capabilities.fullscreen.as_ref();
}

/// Borrows the filled window geometry capability.
pub fn get_sdl_host_window_geometry_capability(
    host: &SdlHost,
) -> Option<&HostWindowGeometryCapability> {
    return host.window_capabilities.geometry.as_ref();
}

/// Borrows the platform window handle of the host's native window, as raw-window-handle defines it.
/// The handle is a borrowed value: SDL owns the window, the borrow cannot outlive the host, and it is
/// only valid on the host's creating thread. A call from another thread, or after the native window
/// is released, returns `HandleError::Unavailable`.
pub fn get_sdl_host_window_handle(host: &SdlHost) -> Result<WindowHandle<'_>, HandleError> {
    if host.created_thread != std::thread::current().id() {
        return Err(HandleError::Unavailable);
    }
    let window = host
        .native
        .window
        .as_ref()
        .ok_or(HandleError::Unavailable)?;
    if host.state.lifecycle() == AppLifecycleState::Background {
        return Err(HandleError::Unavailable);
    }
    return sdl_window_handle(window);
}

/// Borrows the filled window lifecycle capability.
pub fn get_sdl_host_window_lifecycle_capability(
    host: &SdlHost,
) -> Option<&HostWindowLifecycleCapability> {
    return host.window_capabilities.lifecycle.as_ref();
}

/// Borrows the provider-bound resize target that names the host window's content box.
pub fn get_sdl_host_window_resize_target(host: &SdlHost) -> &Ref<WindowResizeTargetHandle> {
    return &host.targets.resize;
}

/// Borrows the filled window size-constraints capability.
pub fn get_sdl_host_window_size_constraints_capability(
    host: &SdlHost,
) -> Option<&HostWindowSizeConstraintsCapability> {
    return host.window_capabilities.size_constraints.as_ref();
}

/// Borrows the filled window state capability.
pub fn get_sdl_host_window_state_capability(host: &SdlHost) -> Option<&HostWindowStateCapability> {
    return host.window_capabilities.state.as_ref();
}

/// Borrows the filled window visibility capability.
pub fn get_sdl_host_window_visibility_capability(
    host: &SdlHost,
) -> Option<&HostWindowVisibilityCapability> {
    return host.window_capabilities.visibility.as_ref();
}

/// Borrows the filled window z-order capability.
pub fn get_sdl_host_window_z_order_capability(
    host: &SdlHost,
) -> Option<&HostWindowZOrderCapability> {
    return host.window_capabilities.z_order.as_ref();
}

// SDL synthesizes finger events from the mouse under SDL_MOUSE_TOUCHID; the mouse itself is already
// reported as the pointer, so those fingers are duplicates.
fn is_mouse_generated_touch(touch_id: u64) -> bool {
    return touch_id == sdl3::sys::touch::SDL_MOUSE_TOUCHID.0;
}

fn live_presentation_surface(state: Arc<ProviderState>) -> WgpuPresentationSurface {
    let width_state = state.clone();
    return WgpuPresentationSurface {
        width: Arc::new(move || width_state.physical_width.load(Ordering::Acquire) as f32),
        height: Arc::new(move || state.physical_height.load(Ordering::Acquire) as f32),
    };
}

/// Whether this host's SDL OpenGL context is current on the calling thread. False on any thread
/// but the creator, for a wgpu host, and once the context is gone; it never changes which context
/// is current.
pub fn is_sdl_host_gl_context_current(host: &SdlHost) -> bool {
    if require_creator_thread(host).is_err()
        || host.state.backend != SdlHostRenderBackend::Gl
        || host.state.gl_lost.load(Ordering::Acquire)
    {
        return false;
    }
    return host
        .native
        .gl_context
        .as_ref()
        .is_some_and(|owner| owner.context.is_current());
}

/// Reports an acquired WGPU frame that must retire before a caller tears down the SDL window.
/// A GL host never has a WGPU frame.
pub fn is_sdl_host_wgpu_frame_open(host: &SdlHost) -> bool {
    return host
        .native
        .gpu
        .as_ref()
        .is_some_and(|gpu| gpu.owner.frame_lease.load(Ordering::Acquire) != 0);
}

/// Makes the selected SDL OpenGL context current on the creator thread.
pub fn make_sdl_host_gl_context_current(host: &SdlHost) -> Result<(), SdlHostFailure> {
    require_creator_thread(host)?;
    if host.state.backend != SdlHostRenderBackend::Gl {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "this SDL host has no GL context",
        ));
    }
    if host.state.gl_lost.load(Ordering::Acquire) {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL GL context is lost",
        ));
    }
    let window = host.native.window.as_ref().ok_or_else(|| {
        failure(
            SdlHostFailureKind::GlContext,
            "the SDL window is no longer live",
        )
    })?;
    let context = host.native.gl_context.as_ref().ok_or_else(|| {
        failure(
            SdlHostFailureKind::GlContext,
            "the SDL GL context is no longer live",
        )
    })?;
    window
        .gl_make_current(&context.context)
        .map_err(|error| failure(SdlHostFailureKind::GlContext, error))?;
    poll_sdl_host_gl_context_loss(host);
    if host.state.gl_lost.load(Ordering::Acquire) {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL GL context is lost",
        ));
    }
    return Ok(());
}

fn mouse_state_to_mask(state: &MouseState) -> u32 {
    return u32::from(state.left())
        | (u32::from(state.right()) << 1)
        | (u32::from(state.middle()) << 2)
        | (u32::from(state.x1()) << 3)
        | (u32::from(state.x2()) << 4);
}

// A device that left before the pump read its addition is no longer listed; its removal follows in
// the same queue, so the addition is passed over.
fn is_sdl_joystick_listed(subsystem: Option<&JoystickSubsystem>, joystick: JoystickId) -> bool {
    return subsystem
        .and_then(|subsystem| return subsystem.joysticks().ok())
        .is_some_and(|listed| return listed.contains(&joystick));
}

fn is_touch_generated_mouse(device: u32) -> bool {
    return device == sdl3::sys::touch::SDL_TOUCH_MOUSEID.0;
}

/// Swaps the GL window buffers on the creator thread.
pub fn present_sdl_host_gl(host: &SdlHost) -> Result<(), SdlHostFailure> {
    require_creator_thread(host)?;
    if host.state.backend == SdlHostRenderBackend::None {
        flight_host_platform_native::desktop::DesktopFeature::warn_no_presentation();
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "this SDL window has no renderer",
        ));
    }
    if host.state.backend != SdlHostRenderBackend::Gl {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "this SDL host has no GL context",
        ));
    }
    poll_sdl_host_gl_context_loss(host);
    if host.state.gl_lost.load(Ordering::Acquire) {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL GL context is lost",
        ));
    }
    host.native
        .window
        .as_ref()
        .ok_or_else(|| {
            failure(
                SdlHostFailureKind::GlContext,
                "the SDL window is no longer live",
            )
        })?
        .gl_swap_window();
    poll_sdl_host_gl_context_loss(host);
    if host.state.gl_lost.load(Ordering::Acquire) {
        return Err(failure(
            SdlHostFailureKind::GlContext,
            "the SDL GL context is lost",
        ));
    }
    return Ok(());
}

/// Polls pending SDL commands and events without taking over the caller's loop.
pub fn pump_sdl_host(host: &mut SdlHost) -> Result<SdlPumpStatus, SdlHostFailure> {
    pump_sdl_host_timeout(host, 0)
}

/// Wait up to timeout_ms for the first event, then dispatch the same turn as [`pump_sdl_host`].
pub fn pump_sdl_host_timeout(
    host: &mut SdlHost,
    timeout_ms: u32,
) -> Result<SdlPumpStatus, SdlHostFailure> {
    require_creator_thread(host)?;
    if !host.state.alive.load(Ordering::Acquire) {
        host.state.finish_keep_awake_on_exit();
        return Ok(SdlPumpStatus::Exit(
            host.state.exit_code.load(Ordering::Acquire),
        ));
    }
    host.drain_commands();
    host.native
        .event_loop
        .as_ref()
        .ok_or_else(|| {
            failure(
                SdlHostFailureKind::EventPump,
                "the SDL event pump is no longer live",
            )
        })?
        .route_pending_events(timeout_ms)?;
    if host.theme_observer.is_listening()
        && let Some(theme) =
            flight_host_platform_native::desktop::DesktopWindow::desktop_theme(host)
    {
        host.theme_observer.update(theme);
    }
    // Keep the lifecycle event queued for retry if the app still has a swapchain frame.
    if is_sdl_host_wgpu_frame_open(host)
        && host.native.events.borrow().iter().any(|queued| {
            matches!(
                queued.event,
                Event::AppWillEnterBackground { .. } | Event::AppDidEnterBackground { .. }
            )
        })
    {
        return Err(failure(
            SdlHostFailureKind::Surface,
            "finish the WGPU frame before suspension",
        ));
    }
    let events: Vec<_> = host.native.events.borrow_mut().drain(..).collect();
    host.close_requested_in_pump = false;
    for event in events {
        host.dispatch_event(event)?;
    }
    poll_sdl_host_gl_context_loss(host);
    if host.state.lifecycle() != AppLifecycleState::Background {
        host.state.fire_scheduled_frames();
    }
    return Ok(if host.state.alive.load(Ordering::Acquire) {
        SdlPumpStatus::Continue
    } else {
        host.state.finish_keep_awake_on_exit();
        SdlPumpStatus::Exit(host.state.exit_code.load(Ordering::Acquire))
    });
}

/// Stops the SDL host's loop on its creator thread. The window is released by destruction.
pub fn request_sdl_host_exit(host: &SdlHost) -> Result<(), SdlHostFailure> {
    require_creator_thread(host)?;
    host.state.alive.store(false, Ordering::Release);
    host.state.finish_keep_awake_on_exit();
    return Ok(());
}

// Queues a window change whose outcome SDL reports on the next pump. A host that is no longer
// alive, or that shuts down before applying the change, settles false.
fn request_window_change(
    state: &Arc<ProviderState>,
    command: impl FnOnce(oneshot::Sender<bool>) -> SdlWindowCommand,
) -> AppProviderFuture<bool> {
    if !state.alive.load(Ordering::Acquire) {
        return Box::pin(async { Ok(false) });
    }
    let (sender, applied) = oneshot::channel();
    state.enqueue(command(sender));
    return Box::pin(async move { Ok(applied.await.unwrap_or(false)) });
}

fn require_creator_thread(host: &SdlHost) -> Result<(), SdlHostFailure> {
    if host.created_thread != std::thread::current().id() {
        return Err(failure(
            SdlHostFailureKind::Thread,
            "create, pump, run, destroy, make-current, and present must execute on the creating thread",
        ));
    }
    return Ok(());
}

/// Replaces the host's GL context with a new one on the same SDL window, created with the window's
/// original GL options, on the creator thread. Use it after the context is lost; on a live context
/// it replaces that one too, reporting its loss first.
///
/// Every GL subscriber hears `lost` (unless it already has for this loss) before the old context is
/// dropped, and `restored` only once the new context is current. Everything bound to the old
/// context is then invalid: the token an earlier `acquire` lent, any `glow` context made from it,
/// and every texture, buffer, program and render state created through it. A caller rebuilds those
/// from a fresh `acquire` on `restored`. On failure the host stays lost and no `restored` is sent,
/// so the call may simply be repeated.
pub fn restore_sdl_host_gl_context(host: &mut SdlHost) -> Result<(), SdlHostFailure> {
    force_sdl_host_gl_context_loss(host)?;
    // Loss validates the window and video subsystem and releases only the GL context.
    let window = host.native.window.as_ref().unwrap();
    let video = host.native.video.as_ref().unwrap();
    configure_gl_attributes(
        video,
        is_sdl_host_transparent(host),
        host.state.gl_options.as_ref(),
        host.native.gl_request_srgb,
        host.native.gl_reset_requested,
    );
    let context = window
        .gl_create_context()
        .map_err(|error| failure(SdlHostFailureKind::GlContext, error))?;
    window
        .gl_make_current(&context)
        .map_err(|error| failure(SdlHostFailureKind::GlContext, error))?;
    let _ = video.gl_set_swap_interval(get_sdl_gl_swap_interval(host.state.gl_options.as_ref()));
    host.native.get_graphics_reset_status = load_gl_get_graphics_reset_status();
    host.native.gl_context = Some(Rc::new(GlOwner {
        context,
        window: window.clone(),
        shared: false,
    }));
    *host.state.gl_token.lock().unwrap() = Some(create_sdl_gl_context_token(&host.state.provider));
    notify_gl_context_restored_subscribers(&host.state.gl_lost, &host.state.gl_subscriptions);
    return Ok(());
}

/// Runs SDL's polling loop until `frame` returns false or the host exits.
pub fn run_sdl_host(
    host: &mut SdlHost,
    frame: impl FnMut(f64) -> bool,
) -> Result<(), SdlHostFailure> {
    let slot = std::cell::RefCell::new(host);
    let result = run_sdl_host_with_access(
        || {
            Ok(Some(std::cell::RefMut::map(slot.borrow_mut(), |host| {
                &mut **host
            })))
        },
        frame,
    )?;
    if result.is_none() {
        return request_sdl_host_exit(slot.into_inner());
    }
    return Ok(());
}

/// Drives a host that must be lent again for each pump. Returning no host from `access`
/// signals loop exit. The host borrow ends before `frame` so drawing and queries can
/// borrow it. Returns the exit code, or None when the callback asks its owner to stop.
pub fn run_sdl_host_with_access<H: std::ops::DerefMut<Target = SdlHost>>(
    mut access: impl FnMut() -> Result<Option<H>, SdlHostFailure>,
    mut frame: impl FnMut(f64) -> bool,
) -> Result<Option<i32>, SdlHostFailure> {
    loop {
        let time = {
            let Some(mut host) = access()? else {
                return Ok(Some(0));
            };
            if let SdlPumpStatus::Exit(code) = pump_sdl_host(&mut host)? {
                return Ok(Some(code));
            }
            (host.state.lifecycle() != AppLifecycleState::Background).then(|| host.state.now())
        };
        if let Some(time) = time
            && !frame(time)
        {
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn screens_from_displays(displays: &[Display], primary: Option<Display>) -> Vec<ScreenInfo> {
    return displays
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(index, display)| {
            display_to_screen(&display, primary.as_ref() == Some(&display), index)
        })
        .collect();
}

// Sets SDL relative mouse mode on the host window and reports whether SDL now reads it as asked.
// Called only on the creator thread while the window is live.
fn sdl_apply_pointer_lock(window_address: usize, enabled: bool) -> bool {
    let window = window_address as *mut sdl3::sys::video::SDL_Window;
    // SAFETY: the callers hold the creator thread and a live host window at this address.
    let set = unsafe { sdl3::sys::mouse::SDL_SetWindowRelativeMouseMode(window, enabled) };
    // SAFETY: same live creator-thread window as above.
    let locked = unsafe { sdl3::sys::mouse::SDL_GetWindowRelativeMouseMode(window) };
    return set && locked == enabled;
}

fn sdl_gl_get_proc_address(name: &str) -> *const c_void {
    let Ok(name) = CString::new(name) else {
        return std::ptr::null();
    };
    let pointer = unsafe { sdl3::sys::video::SDL_GL_GetProcAddress(name.as_ptr()) };
    return pointer.map_or(std::ptr::null(), |function| {
        function as *const () as *const c_void
    });
}

// EGL can accept the context request without enabling reset notification. Query
// the current desktop GL context, and never treat a dispatch stub as capability evidence.
fn load_gl_get_graphics_reset_status() -> Option<GlGetGraphicsResetStatus> {
    let address = sdl_gl_get_proc_address("glGetIntegerv");
    if address.is_null() {
        return None;
    }
    type GetInteger = unsafe extern "system" fn(u32, *mut i32);
    // SAFETY: the newly created GL 3.3+ context is current on this thread.
    let get_integer = unsafe { std::mem::transmute::<*const c_void, GetInteger>(address) };
    let query = |parameter| {
        let mut value = 0;
        unsafe { get_integer(parameter, &mut value) };
        return value;
    };
    let version = (query(0x821B), query(0x821C)); // GL_MAJOR_VERSION, GL_MINOR_VERSION
    let name = select_reset_status_function(
        version,
        |extension| unsafe { sdl3::sys::video::SDL_GL_ExtensionSupported(extension.as_ptr()) },
        query,
    )?;
    let address = sdl_gl_get_proc_address(name);
    if address.is_null() {
        return None;
    }
    // SAFETY: the selected core or extension function returns GLenum and takes no arguments.
    return Some(unsafe {
        std::mem::transmute::<*const c_void, GlGetGraphicsResetStatus>(address)
    });
}

fn select_reset_status_function(
    version: (i32, i32),
    supports: impl Fn(&std::ffi::CStr) -> bool,
    query: impl Fn(u32) -> i32,
) -> Option<&'static str> {
    let name = if version >= (4, 5) || supports(c"GL_KHR_robustness") {
        "glGetGraphicsResetStatus"
    } else if supports(c"GL_ARB_robustness") {
        "glGetGraphicsResetStatusARB"
    } else {
        return None;
    };
    // GL_RESET_NOTIFICATION_STRATEGY must be GL_LOSE_CONTEXT_ON_RESET.
    return (query(0x8256) == 0x8252).then_some(name);
}

fn sdl_gl_context_is_reset(get_graphics_reset_status: Option<GlGetGraphicsResetStatus>) -> bool {
    let Some(get_graphics_reset_status) = get_graphics_reset_status else {
        return false;
    };
    // SAFETY: the loader only returns a function pointer resolved for the host's current context.
    return unsafe { get_graphics_reset_status() } != 0;
}

fn notify_gl_context_lost_subscribers(
    gl_lost: &AtomicBool,
    subscriptions: &Mutex<Vec<Arc<GlSubscription>>>,
) {
    if gl_lost.swap(true, Ordering::AcqRel) {
        return;
    }
    let subscriptions = subscriptions.lock().unwrap().clone();
    for subscription in subscriptions {
        if subscription.active.load(Ordering::Acquire) {
            (subscription.lost)();
        }
    }
}

// Clears the loss and tells each active subscriber the context is back, once per loss.
fn notify_gl_context_restored_subscribers(
    gl_lost: &AtomicBool,
    subscriptions: &Mutex<Vec<Arc<GlSubscription>>>,
) {
    if !gl_lost.swap(false, Ordering::AcqRel) {
        return;
    }
    let subscriptions = subscriptions.lock().unwrap().clone();
    for subscription in subscriptions {
        if subscription.active.load(Ordering::Acquire) {
            (subscription.restored)();
        }
    }
}

fn notify_sdl_host_gl_context_lost(state: &ProviderState) {
    if state.backend == SdlHostRenderBackend::Gl {
        notify_gl_context_lost_subscribers(&state.gl_lost, &state.gl_subscriptions);
    }
}

fn poll_sdl_host_gl_context_loss(host: &SdlHost) {
    if host.state.backend != SdlHostRenderBackend::Gl
        || host.state.gl_lost.load(Ordering::Acquire)
        || !host
            .native
            .gl_context
            .as_ref()
            .is_some_and(|owner| owner.context.is_current())
    {
        return;
    }
    if sdl_gl_context_is_reset(host.native.get_graphics_reset_status) {
        notify_sdl_host_gl_context_lost(&host.state);
    }
}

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

impl Default for SdlHostOptions {
    fn default() -> Self {
        return Self {
            title: "Flight".to_string(),
            width: 800.0,
            height: 600.0,
            visible: true,
            frame: true,
            transparent: false,
            render_backend: SdlHostRenderBackend::Wgpu,
            gl_share_with: None,
            gl_context_options: None,
            gamepad_mappings: Vec::new(),
        };
    }
}

impl fmt::Display for SdlHostFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(&explain_sdl_host_failure(self));
    }
}

impl std::error::Error for SdlHostFailure {}

impl CursorBackend for SdlCursorBackend {
    fn set_cursor(&self, cursor: Option<&str>) {
        self.state
            .enqueue(SdlWindowCommand::Cursor(cursor.map(str::to_string)));
    }
}

impl InputAttachments {
    fn has_active(&self, kind: InputAttachmentKind) -> bool {
        return self
            .list(kind)
            .iter()
            .any(|attachment| attachment.active.load(Ordering::Acquire));
    }

    fn list(&self, kind: InputAttachmentKind) -> Vec<Arc<InputAttachment>> {
        return match kind {
            InputAttachmentKind::Gamepad => self.gamepad.clone(),
            InputAttachmentKind::Keyboard => self.keyboard.clone(),
            InputAttachmentKind::Pointer => self.pointer.clone(),
            InputAttachmentKind::RelativePointer => self.relative_pointer.clone(),
            InputAttachmentKind::Text => self.text.clone(),
            InputAttachmentKind::Wheel => self.wheel.clone(),
        };
    }

    fn list_mut(&mut self, kind: InputAttachmentKind) -> &mut Vec<Arc<InputAttachment>> {
        return match kind {
            InputAttachmentKind::Gamepad => &mut self.gamepad,
            InputAttachmentKind::Keyboard => &mut self.keyboard,
            InputAttachmentKind::Pointer => &mut self.pointer,
            InputAttachmentKind::RelativePointer => &mut self.relative_pointer,
            InputAttachmentKind::Text => &mut self.text,
            InputAttachmentKind::Wheel => &mut self.wheel,
        };
    }
}

impl WgpuCanvasContext for SdlWgpuCanvasContext {
    fn configure(&self, canvas: &WgpuCanvasConfiguration) {
        let Some(owner) = self.owner_on_creator_thread() else {
            return;
        };
        let mut configuration = self.configuration.lock().unwrap();
        configuration.usage = canvas.usage;
        configuration.format = canvas.format;
        configuration.width = canvas.width.max(1);
        configuration.height = canvas.height.max(1);
        configuration.present_mode = wgpu::PresentMode::Fifo;
        configuration.desired_maximum_frame_latency = 2;
        configuration.view_formats.clear();
        configuration.color_space = wgpu::SurfaceColorSpace::Auto;
        if let Some(surface) = owner.surface.lock().unwrap().as_ref() {
            surface.configure(&canvas.device.device, &configuration);
        }
    }

    fn get_current_texture(&self) -> Result<WgpuCanvasFrame, WgpuCanvasFrameError> {
        let owner = self
            .owner_on_creator_thread()
            .ok_or(WgpuCanvasFrameError::Lost)?;
        let slot = owner.surface.lock().unwrap();
        let surface = slot.as_ref().ok_or(WgpuCanvasFrameError::Lost)?;
        return WgpuCanvasFrame::acquire_with_host_lease(surface, &owner.frame_lease);
    }

    fn present(&self, device: &WgpuNativeDevice, frame: WgpuCanvasFrame) {
        if self.owner_on_creator_thread().is_some() {
            present_wgpu_native_surface_frame(device, frame);
        }
    }

    fn unconfigure(&self) {}
}

impl SdlWgpuCanvasContext {
    fn owner_on_creator_thread(&self) -> Option<Arc<SdlWgpuSurfaceOwner>> {
        // The wgpu surface borrows raw SDL window handles released by this thread.
        if self.creator_thread != std::thread::current().id() || !self.alive.load(Ordering::Acquire)
        {
            return None;
        }
        return self.owner.upgrade();
    }
}

impl ProviderState {
    fn window_flag(&self, flag: sdl3::sys::video::SDL_WindowFlags) -> Option<bool> {
        if !self.is_alive_on_creator_thread() {
            return None;
        }
        // SAFETY: the creator thread owns the window until the alive guard is cleared.
        let flags = unsafe { sdl3::sys::video::SDL_GetWindowFlags(self.window_address as *mut _) };
        return Some(flags & flag != 0);
    }

    // flight-lint: allow(f64) ScreenInfo.id is the one-based display index
    fn current_screen_id(&self) -> Option<f64> {
        if !self.is_alive_on_creator_thread() {
            return None;
        }
        use sdl3::sys::video::{SDL_GetDisplayForWindow, SDL_GetDisplays};
        // SAFETY: the guarded window is live. SDL owns the display ids and transfers
        // the array to the caller. Copy only the index before freeing the array.
        unsafe {
            let display = SDL_GetDisplayForWindow(self.window_address as *mut _);
            let mut count = 0;
            let ids = SDL_GetDisplays(&mut count);
            if ids.is_null() {
                return None;
            }
            let index = (0..count).find(|&i| *ids.add(i as usize) == display);
            sdl3::sys::stdinc::SDL_free(ids.cast());
            return index.map(|i| f64::from(i) + 1.0);
        }
    }

    fn configure_wgpu_alpha_mode(&self, _alpha_mode: GpuCanvasAlphaMode) -> bool {
        if !self.is_alive_on_creator_thread() {
            return false;
        }
        let Some(gpu) = &self.gpu else {
            return false;
        };
        let Some(owner) = gpu.owner.upgrade() else {
            return false;
        };
        let configuration = gpu.configuration.lock().unwrap();
        let slot = owner.surface.lock().unwrap();
        let Some(surface) = slot.as_ref() else {
            return false;
        };
        surface.configure(&gpu.native.device, &configuration);
        return true;
    }

    // Releases the attachment when `window` holds it, returning the ownership it was held with.
    fn detach_window(&self, window: &Ref<AppWindow>) -> Option<WindowAttachmentOwnership> {
        let mut attachment = self.attachment.lock().unwrap();
        let (attached, ownership) = attachment.as_ref()?;
        if !attached
            .upgrade()
            .is_some_and(|attached| Arc::ptr_eq(&attached, window))
        {
            return None;
        }
        let ownership = *ownership;
        *attachment = None;
        return Some(ownership);
    }

    fn enqueue(&self, command: SdlWindowCommand) {
        let mut commands = self.commands.lock().unwrap();
        if self.alive.load(Ordering::Acquire) {
            commands.push(command);
        }
    }

    fn finish_keep_awake_on_exit(&self) {
        self.commands
            .lock()
            .unwrap()
            .retain(|command| !matches!(command, SdlWindowCommand::KeepAwake(_)));
        destroy_sdl_keep_awake_state(&mut self.keep_awake.lock().unwrap());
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

    fn is_our_source(&self, source: &InputIngressSource) -> bool {
        return Arc::ptr_eq(&self.provider, &source.provider)
            && Arc::ptr_eq(&self.source_handle, &source.handle);
    }

    fn is_alive_on_creator_thread(&self) -> bool {
        return self.creator_thread == std::thread::current().id()
            && self.alive.load(Ordering::Acquire);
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

    fn logical_height(&self) -> u32 {
        return self.logical_height.load(Ordering::Acquire);
    }

    fn logical_width(&self) -> u32 {
        return self.logical_width.load(Ordering::Acquire);
    }

    fn matches_gl_options(&self, options: Option<&GlContextOptions>) -> bool {
        return options == self.gl_options.as_ref();
    }

    fn now(&self) -> f64 {
        return self.start.elapsed().as_secs_f64() * 1_000.0;
    }

    fn set_lifecycle(&self, state: AppLifecycleState) {
        let encoded = state as u32;
        self.lifecycle.store(encoded, Ordering::Release);
        if self.lifecycle_notified.swap(encoded, Ordering::AcqRel) == encoded {
            return;
        }
        for listener in self.lifecycle_listeners.lock().unwrap().clone() {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)();
            }
        }
    }

    fn set_fullscreen(&self, fullscreen: bool) {
        if self.fullscreen.swap(fullscreen, Ordering::AcqRel) == fullscreen {
            return;
        }
        for listener in self.fullscreen_listeners.lock().unwrap().clone() {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(fullscreen);
            }
        }
    }

    fn set_physical_size(&self, width: u32, height: u32) {
        self.physical_width.store(width, Ordering::Release);
        self.physical_height.store(height, Ordering::Release);
        if self.backend == SdlHostRenderBackend::Wgpu {
            self.enqueue(SdlWindowCommand::ReconfigureWgpu(width, height));
        }
    }

    fn shutdown(&self) {
        self.alive.store(false, Ordering::Release);
        self.canvas_surfaces.lock().unwrap().clear();
        self.frame_callbacks.lock().unwrap().clear();
        *self.input.lock().unwrap() = InputAttachments::default();
        self.commands.lock().unwrap().clear();
        notify_sdl_host_gl_context_lost(self);
        for subscription in self.gl_subscriptions.lock().unwrap().clone() {
            subscription.active.store(false, Ordering::Release);
        }
    }
}

impl EventWatchCallback for SdlLifecycleWatch {
    fn callback(&mut self, event: Event) {
        if matches!(
            event,
            Event::AppWillEnterBackground { .. } | Event::AppDidEnterBackground { .. }
        ) {
            self.0
                .lifecycle
                .store(AppLifecycleState::Background as u32, Ordering::Release);
        }
    }
}

impl SdlNativeState {
    fn resume_wgpu(&self) -> Result<(), SdlHostFailure> {
        let Some(gpu) = &self.gpu else {
            return Ok(());
        };
        if gpu.owner.surface.lock().unwrap().is_some() {
            return Ok(());
        }
        let window = self
            .window
            .as_ref()
            .ok_or_else(|| failure(SdlHostFailureKind::Window, "missing SDL window on resume"))?;
        let surface = create_sdl_presentation_surface(&gpu._instance, window)?;
        let caps = surface.get_capabilities(&gpu._adapter);
        let mut configuration = gpu.shared.configuration.lock().unwrap();
        if !caps.formats.contains(&configuration.format)
            || !caps.usages.contains(configuration.usage)
            || !caps.present_modes.contains(&configuration.present_mode)
            || !caps.alpha_modes.contains(&configuration.alpha_mode)
        {
            return Err(failure(
                SdlHostFailureKind::Surface,
                "incompatible replacement SDL surface",
            ));
        }
        let (width, height) = window.size_in_pixels();
        configuration.width = width.max(1);
        configuration.height = height.max(1);
        surface.configure(&gpu.shared.native.device, &configuration);
        *gpu.owner.surface.lock().unwrap() = Some(surface);
        return Ok(());
    }

    fn reconfigure_wgpu(&mut self, width: u32, height: u32) {
        let Some(gpu) = &self.gpu else {
            return;
        };
        if width == 0 || height == 0 {
            return;
        }
        let mut configuration = gpu.shared.configuration.lock().unwrap();
        configuration.width = width;
        configuration.height = height;
        if let Some(surface) = gpu.owner.surface.lock().unwrap().as_ref() {
            surface.configure(&gpu.shared.native.device, &configuration);
        }
    }

    fn shutdown(&mut self) {
        // The unsafe wgpu surface is released before the raw SDL window handles it references.
        self.gpu.take();
        self.get_graphics_reset_status = None;
        if self.gl_context.is_some() {
            if let Some(video) = &self.video {
                let _ = video.gl_release_current_context();
            }
            self.gl_context.take();
        }
        self.gamepads.clear();
        self.joysticks.clear();
        self.cursor.take();
        if let Some(event_loop) = &self.event_loop {
            event_loop.unregister_window(self.window_id);
        }
        self.events.borrow_mut().clear();
        if let (Some(video), Some(window)) = (&self.video, &self.window) {
            let text_input = video.text_input();
            if text_input.is_active(window) {
                text_input.stop(window);
            }
        }
        self.window.take();
        self.lifecycle_watch.take();
        self.joystick.take();
        self.gamepad.take();
        self.video.take();
        self.sdl.take();
        self.event_loop.take();
    }
}

impl SdlHost {
    /// Whether a pump can already deliver a queued event or complete a requested exit.
    pub fn has_pending_events(&self) -> bool {
        !self.state.alive.load(Ordering::Acquire)
            || !self.native.events.borrow().is_empty()
            || !self.state.commands.lock().unwrap().is_empty()
    }
}

impl SdlEventLoop {
    /// Collect one OS turn into per-window queues without dispatching application callbacks.
    pub fn wait_for_events(&self, timeout_ms: u32) -> Option<bool> {
        self.shared.route_pending_events(timeout_ms).ok()
    }
}

impl SdlEventLoopShared {
    // Drains SDL's process-wide queue once and hands each event to the window it names. An event
    // naming no window (quit, app lifecycle, devices, displays) reaches every live window; one
    // naming a window this loop no longer holds is dropped.
    fn route_pending_events(&self, timeout_ms: u32) -> Result<bool, SdlHostFailure> {
        let events: Vec<Event> = {
            let mut event_pump = self.event_pump.try_borrow_mut().map_err(|_| {
                failure(
                    SdlHostFailureKind::EventPump,
                    "the SDL event pump is already draining",
                )
            })?;
            let Some(event_pump) = event_pump.as_mut() else {
                return Err(failure(
                    SdlHostFailureKind::EventPump,
                    "the SDL event pump is no longer live",
                ));
            };
            let first = if timeout_ms > 0
                && !self
                    .windows
                    .borrow()
                    .iter()
                    .any(|(_, queue)| queue.upgrade().is_some_and(|q| !q.borrow().is_empty()))
            {
                event_pump.wait_event_timeout(std::time::Duration::from_millis(timeout_ms.into()))
            } else {
                None
            };
            first.into_iter().chain(event_pump.poll_iter()).collect()
        };
        let mut windows = self.windows.borrow_mut();
        windows.retain(|(_, queue)| return queue.strong_count() > 0);
        let mut woke = false;
        for event in events {
            if matches!(event, Event::User { type_, .. } if type_ == self.wake_event) {
                woke = true;
                continue;
            }
            match event
                .get_window_id()
                .filter(|window_id| return *window_id != 0)
            {
                Some(window_id) => {
                    let queue = windows
                        .iter()
                        .find(|(id, _)| return *id == window_id)
                        .and_then(|(_, queue)| return queue.upgrade());
                    if let Some(queue) = queue {
                        queue
                            .borrow_mut()
                            .push_back(self.drops.borrow_mut().queue(event));
                    }
                }
                None => {
                    let event = self.drops.borrow_mut().queue(event);
                    for queue in windows
                        .iter()
                        .filter_map(|(_, queue)| return queue.upgrade())
                    {
                        queue.borrow_mut().push_back(event.clone());
                    }
                }
            }
        }
        return Ok(woke
            || windows
                .iter()
                .any(|(_, queue)| queue.upgrade().is_some_and(|q| !q.borrow().is_empty())));
    }

    fn unregister_window(&self, window_id: u32) {
        if let Ok(mut windows) = self.windows.try_borrow_mut() {
            windows.retain(|(id, _)| return *id != window_id);
            self.drops.borrow_mut().active.remove(&window_id);
        }
    }
}

impl SdlKeepAwakeOwner for ProviderState {
    fn enqueue_keep_awake(&self, command: SdlKeepAwakeCommand) {
        self.enqueue(SdlWindowCommand::KeepAwake(command));
    }

    fn is_alive(&self) -> bool {
        return self.alive.load(Ordering::Acquire);
    }

    fn is_creator_thread(&self) -> bool {
        return std::thread::current().id() == self.creator_thread;
    }

    fn keep_awake(&self) -> &Mutex<SdlKeepAwakeState> {
        return &self.keep_awake;
    }
}

impl Drop for SdlEventLoopShared {
    fn drop(&mut self) {
        self.wake.close();
        self.event_pump.get_mut().take();
        SDL_HOST_LIVE.store(false, Ordering::Release);
    }
}

impl Drop for SdlNativeState {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl SdlHost {
    /// Copies a live Canvas surface this SDL host created into `out` as straight-alpha RGBA rows,
    /// top row first, and returns its device extent. Foreign, destroyed, stale-host and
    /// wrong-thread surfaces read nothing.
    pub fn read_canvas_surface_pixels(
        &self,
        out: &mut Vec<u8>,
        surface: &SurfaceRef,
    ) -> Option<(u32, u32)> {
        if !self.state.is_alive_on_creator_thread() {
            return None;
        }
        return flight_host_canvas::read_native_canvas_surface_pixels(
            out,
            &self.native_canvas_host,
            surface,
        );
    }

    fn apply_command(&mut self, command: SdlWindowCommand) {
        match command {
            SdlWindowCommand::KeepAwake(command) => {
                if self.state.alive.load(Ordering::Acquire) {
                    apply_sdl_keep_awake_command(
                        &mut self.state.keep_awake.lock().unwrap(),
                        command,
                    );
                }
                return;
            }
            SdlWindowCommand::GamepadRumble(gamepad, options) => {
                let Some(joystick) = get_sdl_gamepad_joystick_id(&self.native.gamepad_ids, gamepad)
                else {
                    return;
                };
                let strong = rumble_magnitude(options.strong_magnitude);
                let weak = rumble_magnitude(options.weak_magnitude);
                let duration = rumble_duration(options.duration_ms);
                if let Some(gamepad) = self.native.gamepads.get_mut(&joystick) {
                    let _ = gamepad.set_rumble(strong, weak, duration);
                } else if let Some(joystick) = self.native.joysticks.get_mut(&joystick) {
                    let _ = joystick.set_rumble(strong, weak, duration);
                }
                return;
            }
            SdlWindowCommand::ReconfigureWgpu(width, height) => {
                if is_sdl_host_wgpu_frame_open(self) {
                    self.state
                        .enqueue(SdlWindowCommand::ReconfigureWgpu(width, height));
                } else {
                    self.native.reconfigure_wgpu(width, height);
                }
                return;
            }
            SdlWindowCommand::Close => {
                self.state.alive.store(false, Ordering::Release);
                if let Some(window) = &mut self.native.window {
                    window.hide();
                }
                return;
            }
            SdlWindowCommand::TextInput(enabled) => {
                if let (Some(video), Some(window)) = (&self.native.video, &self.native.window) {
                    let text_input = video.text_input();
                    if enabled && !text_input.is_active(window) {
                        text_input.start(window);
                    } else if !enabled && text_input.is_active(window) {
                        text_input.stop(window);
                    }
                }
                return;
            }
            SdlWindowCommand::TextInputArea(rectangle) => {
                if let (Some(video), Some(window)) = (&self.native.video, &self.native.window) {
                    video.text_input().set_rect(window, rectangle, 0);
                }
                return;
            }
            SdlWindowCommand::Cursor(cursor) => {
                let Some(sdl) = &self.native.sdl else {
                    return;
                };
                let translated = translate_sdl_cursor(cursor.as_deref());
                sdl.mouse().show_cursor(translated.is_some());
                if let Some(system_cursor) = translated
                    && let Ok(cursor) = Cursor::from_system(system_cursor)
                {
                    cursor.set();
                    self.native.cursor = Some(cursor);
                }
                return;
            }
            SdlWindowCommand::SetIcon {
                width,
                height,
                mut pixels,
            } => {
                let Some(window) = &mut self.native.window else {
                    return;
                };
                let Some(pitch) = width.checked_mul(4) else {
                    return;
                };
                if let Ok(surface) = Surface::from_data(
                    pixels.as_mut_slice(),
                    width,
                    height,
                    pitch,
                    PixelFormat::RGBA32,
                ) {
                    window.set_icon(surface);
                }
                return;
            }
            _ => {}
        }
        let Some(window) = &mut self.native.window else {
            return;
        };
        match command {
            SdlWindowCommand::AlwaysOnTop(enabled) => unsafe {
                sdl3::sys::video::SDL_SetWindowAlwaysOnTop(window.raw(), enabled);
            },
            SdlWindowCommand::Attention(operation) => {
                let _ = window.flash(operation);
            }
            SdlWindowCommand::Center => {
                window.set_position(WindowPos::Centered, WindowPos::Centered);
            }
            SdlWindowCommand::Configure {
                title,
                width,
                height,
                position,
                resizable,
                frame,
                fullscreen,
                minimized,
                maximized,
                visible,
            } => {
                let _ = window.set_title(&title);
                let _ = window.set_size(width.max(1.0) as u32, height.max(1.0) as u32);
                // A position is promised only when the caller passed one. Apply it before showing
                // the window, because an X11 window manager places a window as it maps.
                if let Some((x, y)) = position {
                    window.set_position(WindowPos::Positioned(x), WindowPos::Positioned(y));
                }
                unsafe {
                    sdl3::sys::video::SDL_SetWindowResizable(window.raw(), resizable);
                    sdl3::sys::video::SDL_SetWindowBordered(window.raw(), frame);
                }
                let _ = window.set_display_mode(None::<DisplayMode>);
                let _ = window.set_fullscreen(fullscreen);
                if minimized {
                    window.minimize();
                } else if maximized {
                    window.maximize();
                } else {
                    window.restore();
                }
                if visible {
                    window.show();
                } else {
                    window.hide();
                }
            }
            SdlWindowCommand::ElementFullscreen(enabled, applied) => {
                // On window systems where a window manager carries out fullscreen, SDL_SyncWindow
                // waits for it; where none can, the window simply stays as it was. Either way the
                // outcome is whether the window reached the requested state, not whether the
                // request was accepted.
                let requested = window.set_display_mode(None::<DisplayMode>).is_ok()
                    && window.set_fullscreen(enabled).is_ok();
                if requested {
                    unsafe { sdl3::sys::video::SDL_SyncWindow(window.raw()) };
                }
                let fullscreen = window.fullscreen_state() != sdl3::video::FullscreenType::Off;
                self.state.set_fullscreen(fullscreen);
                let _ = applied.send(requested && fullscreen == enabled);
            }
            SdlWindowCommand::Focus => {
                window.raise();
            }
            SdlWindowCommand::Fullscreen(enabled) => {
                let requested = window.set_display_mode(None::<DisplayMode>).is_ok()
                    && window.set_fullscreen(enabled).is_ok();
                if requested {
                    unsafe { sdl3::sys::video::SDL_SyncWindow(window.raw()) };
                }
                self.state
                    .set_fullscreen(window.fullscreen_state() != sdl3::video::FullscreenType::Off);
            }
            SdlWindowCommand::Hide => {
                window.hide();
            }
            SdlWindowCommand::Maximize => {
                window.maximize();
            }
            SdlWindowCommand::Minimize => {
                window.minimize();
            }
            SdlWindowCommand::PointerLock(enabled, applied) => {
                let _ = applied.send(sdl_apply_pointer_lock(window.raw() as usize, enabled));
            }
            SdlWindowCommand::Position(x, y) => {
                window.set_position(WindowPos::Positioned(x), WindowPos::Positioned(y));
            }
            SdlWindowCommand::Restore => {
                window.restore();
            }
            SdlWindowCommand::SetMaximumSize(width, height) => {
                let _ = window.set_maximum_size(width, height);
            }
            SdlWindowCommand::SetMinimumSize(width, height) => {
                let _ = window.set_minimum_size(width, height);
            }
            SdlWindowCommand::SetFrame(enabled) => unsafe {
                sdl3::sys::video::SDL_SetWindowBordered(window.raw(), enabled);
            },
            SdlWindowCommand::SetOpacity(opacity) => {
                let _ = window.set_opacity(opacity);
            }
            SdlWindowCommand::SetResizable(enabled) => unsafe {
                sdl3::sys::video::SDL_SetWindowResizable(window.raw(), enabled);
            },
            SdlWindowCommand::SetSize(width, height) => {
                let _ = window.set_size(width, height);
            }
            SdlWindowCommand::SetTitle(title) => {
                let _ = window.set_title(&title);
            }
            SdlWindowCommand::Show => {
                window.show();
            }
            SdlWindowCommand::WarpCursor(x, y) => unsafe {
                sdl3::sys::mouse::SDL_WarpMouseInWindow(window.raw(), x, y);
            },
            SdlWindowCommand::Close
            | SdlWindowCommand::Cursor(_)
            | SdlWindowCommand::GamepadRumble(_, _)
            | SdlWindowCommand::KeepAwake(_)
            | SdlWindowCommand::ReconfigureWgpu(_, _)
            | SdlWindowCommand::SetIcon { .. }
            | SdlWindowCommand::TextInput(_)
            | SdlWindowCommand::TextInputArea(_) => {}
        }
        self.refresh_window_snapshot();
    }

    fn dispatch_close_request(&mut self) {
        // SDL queues both CloseRequested and Quit for the last window, in the same pump batch.
        // They are one user request: ask the close listeners once per batch, so a veto is not
        // asked again by the paired event, and an accepted close is not re-run on a dead host.
        if !self.state.alive.load(Ordering::Acquire) || self.close_requested_in_pump {
            return;
        }
        self.close_requested_in_pump = true;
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
    }

    fn dispatch_event(&mut self, queued: QueuedEvent) -> Result<(), SdlHostFailure> {
        use flight_host_platform_native::desktop::DropPart;
        let QueuedEvent { event, drop_id } = queued;
        if drop_id != 0
            && let Some(listener) = &self.drop_listener
        {
            let part = match &event {
                Event::DropBegin { .. } => DropPart::Begin,
                Event::DropFile { filename, .. } => DropPart::File(filename),
                Event::DropText { filename, .. } => DropPart::Text(filename),
                Event::DropComplete { .. } => DropPart::Complete,
                _ => unreachable!(),
            };
            listener(drop_id, part);
        }
        match event {
            // SDL reports the platform request to close its last window as Quit rather than a
            // window-scoped CloseRequested on some backends. It is still a request and must honor
            // the same close veto. AppTerminating is an irrevocable platform termination signal.
            Event::Quit { .. } => self.dispatch_close_request(),
            Event::AppTerminating { .. } => {
                self.state.alive.store(false, Ordering::Release);
            }
            Event::AppWillEnterBackground { .. } | Event::AppDidEnterBackground { .. } => {
                if let Some(gpu) = &self.native.gpu {
                    drop(gpu.owner.surface.lock().unwrap().take());
                }
                self.state.set_lifecycle(AppLifecycleState::Background);
            }
            Event::AppWillEnterForeground { .. } => {}
            Event::AppDidEnterForeground { .. } => {
                self.native.resume_wgpu()?;
                if let Some(window) = &self.native.window {
                    let (width, height) = window.size_in_pixels();
                    self.state.physical_width.store(width, Ordering::Release);
                    self.state.physical_height.store(height, Ordering::Release);
                }
                self.state.set_lifecycle(AppLifecycleState::Active);
            }
            Event::Window {
                timestamp,
                window_id,
                win_event,
            } if self.is_our_window(window_id) => self.dispatch_window_event(timestamp, win_event),
            Event::KeyDown {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                ..
            } if self.is_our_window(window_id) => {
                *self.state.modifiers.lock().unwrap() = keymod;
                let data = build_sdl_keyboard_data(keycode, scancode, keymod, repeat, timestamp);
                for sink in self.state.input_sinks(InputAttachmentKind::Keyboard) {
                    (sink.key_down)(&data);
                }
            }
            Event::KeyUp {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                ..
            } if self.is_our_window(window_id) => {
                *self.state.modifiers.lock().unwrap() = keymod;
                let data = build_sdl_keyboard_data(keycode, scancode, keymod, repeat, timestamp);
                for sink in self.state.input_sinks(InputAttachmentKind::Keyboard) {
                    (sink.key_up)(&data);
                }
            }
            Event::TextInput {
                window_id, text, ..
            } if self.is_our_window(window_id) => {
                let data = build_sdl_text_data(&text, false, -1, -1);
                for sink in self.state.input_sinks(InputAttachmentKind::Text) {
                    (sink.text_input)(&data);
                }
            }
            Event::TextEditing {
                window_id,
                text,
                start,
                length,
                ..
            } if self.is_our_window(window_id) => {
                let data = build_sdl_text_data(&text, true, start, length);
                for sink in self.state.input_sinks(InputAttachmentKind::Text) {
                    (sink.text_edit)(&data);
                }
            }
            Event::MouseMotion {
                timestamp,
                window_id,
                which,
                mousestate,
                x,
                y,
                xrel,
                yrel,
            } if self.is_our_window(window_id) && !is_touch_generated_mouse(which) => {
                self.dispatch_mouse_motion(timestamp, &mousestate, x, y, xrel, yrel);
            }
            Event::MouseButtonDown {
                timestamp,
                window_id,
                which,
                mouse_btn,
                x,
                y,
                ..
            } if self.is_our_window(window_id) && !is_touch_generated_mouse(which) => {
                self.dispatch_mouse_button(timestamp, mouse_btn, x, y, true);
            }
            Event::MouseButtonUp {
                timestamp,
                window_id,
                which,
                mouse_btn,
                x,
                y,
                ..
            } if self.is_our_window(window_id) && !is_touch_generated_mouse(which) => {
                self.dispatch_mouse_button(timestamp, mouse_btn, x, y, false);
            }
            Event::MouseWheel {
                timestamp,
                window_id,
                which,
                x,
                y,
                direction,
                mouse_x,
                mouse_y,
                ..
            } if self.is_our_window(window_id) && !is_touch_generated_mouse(which) => {
                let data = build_sdl_wheel_data(
                    mouse_x,
                    mouse_y,
                    x,
                    y,
                    direction,
                    self.state.pointer_buttons.load(Ordering::Acquire),
                    *self.state.modifiers.lock().unwrap(),
                    timestamp,
                );
                for sink in self.state.input_sinks(InputAttachmentKind::Wheel) {
                    (sink.wheel)(&data);
                }
            }
            Event::FingerDown {
                timestamp,
                touch_id,
                finger_id,
                x,
                y,
                dx,
                dy,
                pressure,
                window_id,
                ..
            } if self.is_our_window(window_id) && !is_mouse_generated_touch(touch_id) => {
                self.dispatch_touch(
                    timestamp,
                    touch_id,
                    finger_id,
                    x,
                    y,
                    dx,
                    dy,
                    pressure,
                    TouchPhase::Down,
                );
            }
            Event::FingerMotion {
                timestamp,
                touch_id,
                finger_id,
                x,
                y,
                dx,
                dy,
                pressure,
                window_id,
                ..
            } if self.is_our_window(window_id) && !is_mouse_generated_touch(touch_id) => {
                self.dispatch_touch(
                    timestamp,
                    touch_id,
                    finger_id,
                    x,
                    y,
                    dx,
                    dy,
                    pressure,
                    TouchPhase::Move,
                );
            }
            Event::FingerUp {
                timestamp,
                touch_id,
                finger_id,
                x,
                y,
                dx,
                dy,
                pressure,
                window_id,
                ..
            } if self.is_our_window(window_id) && !is_mouse_generated_touch(touch_id) => {
                self.dispatch_touch(
                    timestamp,
                    touch_id,
                    finger_id,
                    x,
                    y,
                    dx,
                    dy,
                    pressure,
                    TouchPhase::Up,
                );
            }
            Event::FingerCanceled {
                timestamp,
                touch_id,
                finger_id,
                x,
                y,
                dx,
                dy,
                pressure,
                window_id,
                ..
            } if self.is_our_window(window_id) && !is_mouse_generated_touch(touch_id) => {
                self.dispatch_touch(
                    timestamp,
                    touch_id,
                    finger_id,
                    x,
                    y,
                    dx,
                    dy,
                    pressure,
                    TouchPhase::Cancel,
                );
            }
            Event::DropFile {
                window_id,
                filename,
                ..
            } if window_id == 0 || self.is_our_window(window_id) => {
                let listeners = self.state.drop_file_listeners.lock().unwrap().clone();
                for listener in listeners {
                    if listener.active.load(Ordering::Acquire) {
                        (listener.callback)(&filename);
                    }
                }
            }
            Event::GamepadAdded { which, .. }
                if is_sdl_joystick_listed(self.native.joystick.as_ref(), which) =>
            {
                if self.native.joysticks.contains_key(&which) {
                    self.remove_gamepad(which);
                }
                self.open_gamepad(which)?;
            }
            Event::GamepadRemoved { which, .. } => self.remove_gamepad(which),
            Event::GamepadAxisMotion {
                timestamp,
                which,
                axis,
                value,
            } => self.dispatch_gamepad_axis(timestamp, which, axis, value),
            Event::GamepadButtonDown {
                timestamp,
                which,
                button,
            } => self.dispatch_gamepad_button(timestamp, which, button, true),
            Event::GamepadButtonUp {
                timestamp,
                which,
                button,
            } => self.dispatch_gamepad_button(timestamp, which, button, false),
            Event::JoyDeviceAdded { which, .. }
                if is_sdl_joystick_listed(self.native.joystick.as_ref(), which) =>
            {
                self.open_joystick(which)?;
            }
            Event::JoyDeviceRemoved { which, .. } => self.remove_gamepad(which),
            Event::JoyAxisMotion {
                timestamp,
                which,
                axis_idx,
                value,
            } => self.dispatch_raw_gamepad_axis(timestamp, which, axis_idx, value),
            Event::JoyButtonDown {
                timestamp,
                which,
                button_idx,
            } => self.dispatch_raw_gamepad_button(timestamp, which, button_idx, true),
            Event::JoyButtonUp {
                timestamp,
                which,
                button_idx,
            } => self.dispatch_raw_gamepad_button(timestamp, which, button_idx, false),
            _ => {}
        }
        return Ok(());
    }

    fn dispatch_gamepad_axis(
        &self,
        timestamp: u64,
        which: JoystickId,
        axis: sdl3::gamepad::Axis,
        value: i16,
    ) {
        let Some(gamepad) = get_sdl_gamepad_id(&self.native.gamepad_ids, which) else {
            return;
        };
        if let Some(data) = build_sdl_gamepad_axis_data(gamepad, axis, value, timestamp) {
            for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
                (sink.gamepad_axis_move)(&data);
            }
        } else if let Some(data) = build_sdl_trigger_data(gamepad, axis, value, timestamp) {
            const TRIGGER_PRESS_THRESHOLD: f32 = 0.5;
            let pressed = data.value >= TRIGGER_PRESS_THRESHOLD;
            let key = (gamepad, data.button);
            let transitioned = {
                let mut trigger_buttons = self.state.trigger_buttons.lock().unwrap();
                let previous = trigger_buttons.get(&key).copied().unwrap_or(false);
                if previous == pressed {
                    false
                } else {
                    if pressed {
                        trigger_buttons.insert(key, true);
                    } else {
                        trigger_buttons.remove(&key);
                    }
                    true
                }
            };
            if !transitioned {
                return;
            }
            for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
                if pressed {
                    (sink.gamepad_button_down)(&data);
                } else {
                    (sink.gamepad_button_up)(&data);
                }
            }
        }
    }

    fn dispatch_gamepad_button(
        &self,
        timestamp: u64,
        which: JoystickId,
        button: sdl3::gamepad::Button,
        pressed: bool,
    ) {
        let Some(gamepad) = get_sdl_gamepad_id(&self.native.gamepad_ids, which) else {
            return;
        };
        let Some(data) = build_sdl_gamepad_button_data(gamepad, button, pressed, timestamp) else {
            return;
        };
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            if pressed {
                (sink.gamepad_button_down)(&data);
            } else {
                (sink.gamepad_button_up)(&data);
            }
        }
    }

    fn dispatch_raw_gamepad_axis(&self, timestamp: u64, which: JoystickId, axis: u8, value: i16) {
        if !self.native.joysticks.contains_key(&which) {
            return;
        }
        let Some(gamepad) = get_sdl_gamepad_id(&self.native.gamepad_ids, which) else {
            return;
        };
        let data = build_sdl_raw_gamepad_axis_data(gamepad, axis, value, timestamp);
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            (sink.gamepad_axis_move)(&data);
        }
    }

    fn dispatch_raw_gamepad_button(
        &self,
        timestamp: u64,
        which: JoystickId,
        button: u8,
        pressed: bool,
    ) {
        if !self.native.joysticks.contains_key(&which) {
            return;
        }
        let Some(gamepad) = get_sdl_gamepad_id(&self.native.gamepad_ids, which) else {
            return;
        };
        let data = build_sdl_raw_gamepad_button_data(gamepad, button, pressed, timestamp);
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            if pressed {
                (sink.gamepad_button_down)(&data);
            } else {
                (sink.gamepad_button_up)(&data);
            }
        }
    }

    fn dispatch_mouse_button(
        &self,
        timestamp: u64,
        mouse_button: MouseButton,
        x: f32,
        y: f32,
        pressed: bool,
    ) {
        let button = translate_sdl_mouse_button(mouse_button);
        let buttons = if pressed {
            self.state
                .pointer_buttons
                .fetch_or(button.mask, Ordering::AcqRel)
                | button.mask
        } else {
            self.state
                .pointer_buttons
                .fetch_and(!button.mask, Ordering::AcqRel)
                & !button.mask
        };
        *self.state.pointer_position.lock().unwrap() = (x, y);
        let mut data = build_sdl_pointer_data(
            x,
            y,
            0.0,
            0.0,
            buttons,
            *self.state.modifiers.lock().unwrap(),
            timestamp,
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

    fn dispatch_mouse_motion(
        &self,
        timestamp: u64,
        mouse_state: &MouseState,
        x: f32,
        y: f32,
        x_relative: f32,
        y_relative: f32,
    ) {
        let buttons = mouse_state_to_mask(mouse_state);
        self.state.pointer_buttons.store(buttons, Ordering::Release);
        *self.state.pointer_position.lock().unwrap() = (x, y);
        let data = build_sdl_pointer_data(
            x,
            y,
            x_relative,
            y_relative,
            buttons,
            *self.state.modifiers.lock().unwrap(),
            timestamp,
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            (sink.pointer_move)(&data);
        }
        for sink in self.state.input_sinks(InputAttachmentKind::RelativePointer) {
            (sink.pointer_move_relative)(&data);
        }
    }

    #[allow(clippy::too_many_arguments)]
    // SDL's window enter and leave events carry no position, so a crossing reports the last
    // position the host saw.
    fn dispatch_pointer_crossing(&self, timestamp: u64, entered: bool) {
        let (x, y) = *self.state.pointer_position.lock().unwrap();
        let data = build_sdl_pointer_data(
            x,
            y,
            0.0,
            0.0,
            self.state.pointer_buttons.load(Ordering::Acquire),
            *self.state.modifiers.lock().unwrap(),
            timestamp,
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            if entered {
                (sink.pointer_enter)(&data);
            } else {
                (sink.pointer_leave)(&data);
            }
        }
    }

    fn dispatch_resize_listeners(&self) {
        let width = self.state.logical_width() as f32;
        let height = self.state.logical_height() as f32;
        let scale = f64::from(f32::from_bits(
            self.state.scale_factor.load(Ordering::Acquire),
        ));
        for listener in self.state.resize_listeners.lock().unwrap().clone() {
            if listener.active.load(Ordering::Acquire) {
                (listener.callback)(width, height, scale);
            }
        }
    }

    fn dispatch_touch(
        &self,
        timestamp: u64,
        touch: u64,
        finger: u64,
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
        pressure: f32,
        phase: TouchPhase,
    ) {
        let contact = (touch, finger);
        let pointer_id = {
            let mut ids = self.state.touch_ids.lock().unwrap();
            if let Some(pointer_id) = ids.get(&contact) {
                *pointer_id
            } else {
                let used: BTreeSet<i32> = ids.values().copied().collect();
                let pointer_id = (1..).find(|id| !used.contains(id)).unwrap_or(i32::MAX);
                ids.insert(contact, pointer_id);
                pointer_id
            }
        };
        let device_id = {
            let mut ids = self.state.touch_device_ids.lock().unwrap();
            if let Some(device_id) = ids.get(&touch) {
                *device_id
            } else {
                let used: BTreeSet<i32> = ids.values().copied().collect();
                let device_id = (0..).find(|id| !used.contains(id)).unwrap_or(i32::MAX);
                ids.insert(touch, device_id);
                device_id
            }
        };
        let is_primary = {
            let mut primary = self.state.primary_touch.lock().unwrap();
            if primary.is_none() {
                *primary = Some(contact);
            }
            *primary == Some(contact)
        };
        let active = matches!(phase, TouchPhase::Down | TouchPhase::Move);
        let data = build_sdl_touch_data(
            device_id,
            pointer_id,
            x,
            y,
            delta_x,
            delta_y,
            pressure,
            f64::from(self.state.logical_width()),
            f64::from(self.state.logical_height()),
            is_primary,
            active,
            *self.state.modifiers.lock().unwrap(),
            timestamp,
        );
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            match phase {
                TouchPhase::Down => (sink.pointer_down)(&data),
                TouchPhase::Move => (sink.pointer_move)(&data),
                TouchPhase::Up => (sink.pointer_up)(&data),
                TouchPhase::Cancel => (sink.pointer_cancel)(&data),
            }
        }
        if matches!(phase, TouchPhase::Up | TouchPhase::Cancel) {
            self.state.touch_ids.lock().unwrap().remove(&contact);
            let mut primary = self.state.primary_touch.lock().unwrap();
            if *primary == Some(contact) {
                *primary = self.state.touch_ids.lock().unwrap().keys().next().copied();
            }
        }
    }

    fn dispatch_window_event(&mut self, timestamp: u64, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.dispatch_close_request(),
            WindowEvent::FocusGained => {
                if self.state.lifecycle() != AppLifecycleState::Background {
                    self.state.set_lifecycle(AppLifecycleState::Active);
                }
                let listeners = self.state.focus_listeners.lock().unwrap().clone();
                for listener in listeners {
                    if listener.active.load(Ordering::Acquire) {
                        (listener.focus)();
                    }
                }
            }
            WindowEvent::FocusLost => {
                if self.state.lifecycle() != AppLifecycleState::Background {
                    self.state.set_lifecycle(AppLifecycleState::Inactive);
                }
                self.release_pointer_buttons();
                let listeners = self.state.focus_listeners.lock().unwrap().clone();
                for listener in listeners {
                    if listener.active.load(Ordering::Acquire) {
                        (listener.blur)();
                    }
                }
            }
            WindowEvent::Moved(x, y) => {
                self.state.window_x.store(x, Ordering::Release);
                self.state.window_y.store(y, Ordering::Release);
                for listener in self.state.move_listeners.lock().unwrap().clone() {
                    if listener.active.load(Ordering::Acquire) {
                        (listener.callback)(x as f32, y as f32);
                    }
                }
            }
            WindowEvent::Resized(width, height) => {
                self.state
                    .logical_width
                    .store(width.max(0) as u32, Ordering::Release);
                self.state
                    .logical_height
                    .store(height.max(0) as u32, Ordering::Release);
                self.dispatch_resize_listeners();
            }
            WindowEvent::PixelSizeChanged(width, height) => {
                let width = width.max(0) as u32;
                let height = height.max(0) as u32;
                self.state.physical_width.store(width, Ordering::Release);
                self.state.physical_height.store(height, Ordering::Release);
                self.native.reconfigure_wgpu(width, height);
            }
            WindowEvent::DisplayChanged(_) => self.refresh_screens(),
            WindowEvent::Exposed => dispatch_expose_listeners(&self.state),
            WindowEvent::Shown => {
                dispatch_visibility_listeners(&self.state, true);
                self.refresh_window_snapshot();
            }
            WindowEvent::Hidden => {
                dispatch_visibility_listeners(&self.state, false);
                self.refresh_window_snapshot();
            }
            WindowEvent::Minimized => {
                self.refresh_window_snapshot();
                dispatch_state_listeners(&self.state, true, false);
            }
            WindowEvent::Maximized => {
                self.refresh_window_snapshot();
                dispatch_state_listeners(&self.state, false, true);
            }
            WindowEvent::Restored => {
                self.refresh_window_snapshot();
                dispatch_state_listeners(&self.state, false, false);
            }
            WindowEvent::MouseEnter => self.dispatch_pointer_crossing(timestamp, true),
            WindowEvent::MouseLeave => self.dispatch_pointer_crossing(timestamp, false),
            WindowEvent::EnterFullscreen => {
                self.state.set_fullscreen(true);
                self.refresh_window_snapshot();
            }
            WindowEvent::LeaveFullscreen => {
                self.state.set_fullscreen(false);
                self.refresh_window_snapshot();
            }
            _ => {}
        }
    }

    fn drain_commands(&mut self) {
        let commands = {
            let mut commands = self.state.commands.lock().unwrap();
            std::mem::take(&mut *commands)
        };
        for command in commands {
            self.apply_command(command);
        }
    }

    fn is_our_window(&self, window_id: u32) -> bool {
        return self
            .native
            .window
            .as_ref()
            .is_some_and(|window| window.id() == window_id);
    }

    fn open_gamepad(&mut self, joystick: JoystickId) -> Result<(), SdlHostFailure> {
        if self.native.gamepads.contains_key(&joystick) {
            return Ok(());
        }
        let subsystem = self.native.gamepad.as_ref().ok_or_else(|| {
            failure(
                SdlHostFailureKind::Gamepad,
                "the SDL gamepad subsystem is no longer live",
            )
        })?;
        let gamepad = subsystem
            .open(joystick)
            .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
        let id = connect_sdl_gamepad_id(&mut self.native.gamepad_ids, joystick);
        let label = gamepad
            .name()
            .unwrap_or_else(|| format!("SDL gamepad {}", subsystem.guid_for_id(joystick)));
        let data = InputGamepadConnectData {
            native_device_id: None,
            gamepad: id,
            id: label,
            mapping: GamepadMapping::Standard,
            product_id: gamepad.product_id(),
            vendor_id: gamepad.vendor_id(),
            ..InputGamepadConnectData::default()
        };
        self.native.gamepads.insert(joystick, gamepad);
        self.state.gamepads.lock().unwrap().insert(id, data.clone());
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            (sink.gamepad_connect)(&data);
        }
        return Ok(());
    }

    fn open_joystick(&mut self, joystick: JoystickId) -> Result<(), SdlHostFailure> {
        if self.native.joysticks.contains_key(&joystick)
            || self.native.gamepads.contains_key(&joystick)
        {
            return Ok(());
        }
        let gamepad_subsystem = self.native.gamepad.as_ref().ok_or_else(|| {
            failure(
                SdlHostFailureKind::Gamepad,
                "the SDL gamepad subsystem is no longer live",
            )
        })?;
        if gamepad_subsystem.is_gamepad(joystick) {
            return Ok(());
        }
        let joystick_subsystem = self.native.joystick.as_ref().ok_or_else(|| {
            failure(
                SdlHostFailureKind::Gamepad,
                "the SDL joystick subsystem is no longer live",
            )
        })?;
        let raw = joystick_subsystem
            .open(joystick)
            .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
        let id = connect_sdl_gamepad_id(&mut self.native.gamepad_ids, joystick);
        let data = InputGamepadConnectData {
            native_device_id: None,
            gamepad: id,
            id: raw.name(),
            mapping: GamepadMapping::Raw,
            product_id: raw_joystick_product_id(&raw),
            vendor_id: raw_joystick_vendor_id(&raw),
            ..InputGamepadConnectData::default()
        };
        self.native.joysticks.insert(joystick, raw);
        self.state.gamepads.lock().unwrap().insert(id, data.clone());
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            (sink.gamepad_connect)(&data);
        }
        return Ok(());
    }

    fn open_initial_gamepads(&mut self) -> Result<(), SdlHostFailure> {
        let joysticks = self
            .native
            .joystick
            .as_ref()
            .ok_or_else(|| {
                failure(
                    SdlHostFailureKind::Gamepad,
                    "the SDL joystick subsystem is no longer live",
                )
            })?
            .joysticks()
            .map_err(|error| failure(SdlHostFailureKind::Gamepad, error))?;
        for joystick in joysticks {
            if self
                .native
                .gamepad
                .as_ref()
                .is_some_and(|subsystem| subsystem.is_gamepad(joystick))
            {
                self.open_gamepad(joystick)?;
            } else {
                self.open_joystick(joystick)?;
            }
        }
        return Ok(());
    }

    fn refresh_screens(&self) {
        if let Some(video) = &self.native.video {
            let displays = video.displays().unwrap_or_default();
            let screens = screens_from_displays(&displays, video.get_primary_display().ok());
            *self.state.displays.lock().unwrap() = displays;
            *self.state.screens.lock().unwrap() = screens;
        }
    }

    fn refresh_window_snapshot(&mut self) {
        let Some(window) = &self.native.window else {
            return;
        };
        let (x, y) = window.position();
        let (logical_width, logical_height) = window.size();
        let (physical_width, physical_height) = window.size_in_pixels();
        self.state.window_x.store(x, Ordering::Release);
        self.state.window_y.store(y, Ordering::Release);
        self.state
            .logical_width
            .store(logical_width, Ordering::Release);
        self.state
            .logical_height
            .store(logical_height, Ordering::Release);
        self.state
            .physical_width
            .store(physical_width, Ordering::Release);
        self.state
            .physical_height
            .store(physical_height, Ordering::Release);
        self.state
            .scale_factor
            .store(window.display_scale().to_bits(), Ordering::Release);
        self.native
            .reconfigure_wgpu(physical_width, physical_height);
    }

    fn release_pointer_buttons(&self) {
        let buttons = self.state.pointer_buttons.swap(0, Ordering::AcqRel);
        if buttons == 0 {
            return;
        }
        let (x, y) = *self.state.pointer_position.lock().unwrap();
        let data =
            build_sdl_pointer_data(x, y, 0.0, 0.0, 0, *self.state.modifiers.lock().unwrap(), 0);
        for sink in self.state.input_sinks(InputAttachmentKind::Pointer) {
            (sink.pointer_cancel)(&data);
        }
    }

    fn remove_gamepad(&mut self, joystick: JoystickId) {
        self.native.gamepads.remove(&joystick);
        self.native.joysticks.remove(&joystick);
        let Some(id) = disconnect_sdl_gamepad_id(&mut self.native.gamepad_ids, joystick) else {
            return;
        };
        let Some(data) = self.state.gamepads.lock().unwrap().remove(&id) else {
            return;
        };
        self.state
            .trigger_buttons
            .lock()
            .unwrap()
            .retain(|(gamepad, _), _| *gamepad != id);
        for sink in self.state.input_sinks(InputAttachmentKind::Gamepad) {
            (sink.gamepad_disconnect)(&data);
        }
    }

    fn shutdown(&mut self) {
        if let Some(flight_render_wgpu::WgpuRenderTarget::Screen(screen)) =
            self.render_target.take()
            && let Ok(mut target) = screen.try_write()
        {
            flight_render_wgpu::destroy_wgpu_screen_render_target(&mut target);
        }
        self.state.shutdown();
        if self.native.video.is_some() {
            destroy_sdl_keep_awake_state(&mut self.state.keep_awake.lock().unwrap());
        }
        self.native.shutdown();
    }
}

impl HasDisplayHandle for SdlHost {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        return get_sdl_host_display_handle(self);
    }
}

impl HasWindowHandle for SdlHost {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        return get_sdl_host_window_handle(self);
    }
}

impl Drop for SdlHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn raw_joystick_product_id(joystick: &Joystick) -> Option<u16> {
    // SAFETY: the host owns this live SDL joystick handle.
    let value = unsafe { sdl3::sys::joystick::SDL_GetJoystickProduct(joystick.raw()) };
    return (value != 0).then_some(value);
}

fn raw_joystick_vendor_id(joystick: &Joystick) -> Option<u16> {
    // SAFETY: the host owns this live SDL joystick handle.
    let value = unsafe { sdl3::sys::joystick::SDL_GetJoystickVendor(joystick.raw()) };
    return (value != 0).then_some(value);
}

fn rumble_duration(value: f32) -> u32 {
    return if value.is_finite() {
        value.clamp(0.0, u32::MAX as f32).round() as u32
    } else {
        0
    };
}

fn rumble_magnitude(value: f32) -> u16 {
    return if value.is_finite() {
        (value.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16
    } else {
        0
    };
}

#[derive(Clone, Copy)]
enum TouchPhase {
    Cancel,
    Down,
    Move,
    Up,
}

/// Whether SDL retained the transparent flag for this live window.
pub fn is_sdl_host_transparent(host: &SdlHost) -> bool {
    host.state
        .window_flag(sdl3::sys::video::SDL_WINDOW_TRANSPARENT)
        == Some(true)
}

fn build_window(
    builder: &sdl3::video::WindowBuilder,
    transparent: bool,
) -> Result<Window, sdl3::video::WindowBuildError> {
    if !transparent {
        return builder.build();
    }
    // SDL reads this process-wide hint synchronously while creating the X11 window.
    const HINT: &str = "SDL_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR";
    let previous = sdl3::hint::get(HINT);
    sdl3::hint::set_with_priority(HINT, "0", &sdl3::hint::Hint::Override);
    let result = builder.build();
    unsafe {
        sdl3::sys::hints::SDL_ResetHint(
            sdl3::sys::hints::SDL_HINT_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR,
        );
    }
    if let Some(previous) = previous
        && sdl3::hint::get(HINT).as_ref() != Some(&previous)
    {
        sdl3::hint::set_with_priority(HINT, &previous, &sdl3::hint::Hint::Override);
    }
    result
}

impl SdlHost {
    /// Create a cross-thread wake handle for this window's shared event loop.
    pub fn wake_handle(&self) -> Option<flight_host_platform_native::desktop::NativeWakeHandle> {
        self.native
            .event_loop
            .as_ref()
            .map(|shared| shared.wake.handle())
    }
}
