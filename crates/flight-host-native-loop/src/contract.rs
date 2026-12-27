//! Caller-driven native event dispatch and window lifetime.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeBackendKind {
    #[cfg(feature = "sdl")]
    Sdl,
    #[cfg(feature = "winit")]
    Winit,
    #[cfg(any(test, feature = "test-support"))]
    Test,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePumpStatus {
    Continue,
    Exit(i32),
    Unavailable,
}

/// A ready loop has queued work, a requested exit, or an explicit wake.
/// Waiting never invokes the application's event handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeWaitStatus {
    TimedOut,
    Ready,
    Unavailable,
}

struct LoopState {
    kind: NativeBackendKind,
    active: Cell<bool>,
    destroyed: Cell<bool>,
    exit_requested: Cell<bool>,
    last_exit: Cell<i32>,
    // Why the last refused or failed pump returned `Unavailable`.
    pump_failure: RefCell<Option<String>>,
    windows: RefCell<Vec<Weak<WindowState>>>,
    #[cfg(feature = "sdl")]
    sdl: RefCell<Option<flight_host_sdl::SdlEventLoop>>,
    #[cfg(feature = "winit")]
    winit: RefCell<Option<flight_host_winit::WinitEventLoop>>,
}

enum Backend {
    #[cfg(feature = "sdl")]
    Sdl(Box<flight_host_sdl::SdlHost>),
    #[cfg(feature = "winit")]
    Winit(Box<flight_host_winit::WinitHost>),
    #[cfg(any(test, feature = "test-support"))]
    Test(Cell<bool>),
}

struct WindowState {
    backend: RefCell<Option<Backend>>,
    parent: Rc<LoopState>,
    exit_code: Cell<Option<i32>>,
}

/// Owns the shared native queue. Rc keeps every operation creator-thread confined.
pub struct NativeEventLoop(Rc<LoopState>);
/// Owns one backend host and retains the shared loop until the host is released.
pub struct NativeWindow(Rc<WindowState>);

/// Exclusive dispatch scope for blocking backend runs and nonblocking pumps.
pub struct NativeDispatch<'a>(&'a Cell<bool>);

impl Drop for NativeDispatch<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

pub fn create_native_event_loop(kind: NativeBackendKind) -> NativeEventLoop {
    return NativeEventLoop(Rc::new(LoopState {
        kind,
        active: Cell::new(false),
        destroyed: Cell::new(false),
        exit_requested: Cell::new(false),
        last_exit: Cell::new(0),
        pump_failure: RefCell::new(None),
        windows: RefCell::new(Vec::new()),
        #[cfg(feature = "sdl")]
        sdl: RefCell::new(None),
        #[cfg(feature = "winit")]
        winit: RefCell::new(None),
    }));
}

pub fn accepts_native_window(owner: &NativeEventLoop, kind: NativeBackendKind) -> bool {
    return owner.0.kind == kind && !owner.0.destroyed.get() && !owner.0.active.get();
}

pub fn is_native_event_loop_dispatching(owner: &NativeEventLoop) -> bool {
    return owner.0.active.get();
}

pub fn claim_native_dispatch(owner: &NativeEventLoop) -> Option<NativeDispatch<'_>> {
    return claim(&owner.0);
}

fn claim(state: &LoopState) -> Option<NativeDispatch<'_>> {
    if state.destroyed.get() || state.active.replace(true) {
        return None;
    }
    return Some(NativeDispatch(&state.active));
}

fn describe_claim_refusal(state: &LoopState) -> &'static str {
    if state.destroyed.get() {
        return "the native event loop was destroyed";
    }
    return "the native event loop is already dispatching; pump it after the current call returns";
}

fn refuse_pump(state: &LoopState, reason: impl Into<String>) -> NativePumpStatus {
    state.pump_failure.replace(Some(reason.into()));
    return NativePumpStatus::Unavailable;
}

fn register(owner: &NativeEventLoop, backend: Backend) -> NativeWindow {
    let window = Rc::new(WindowState {
        backend: RefCell::new(Some(backend)),
        parent: owner.0.clone(),
        exit_code: Cell::new(None),
    });
    let mut windows = owner.0.windows.borrow_mut();
    windows.retain(|entry| entry.strong_count() != 0);
    windows.push(Rc::downgrade(&window));
    return NativeWindow(window);
}

#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn create_test_native_window(owner: &NativeEventLoop) -> Option<NativeWindow> {
    let _claim = claim_native_dispatch(owner)?;
    return Some(register(owner, Backend::Test(Cell::new(false))));
}

pub fn is_native_window_live(window: &NativeWindow) -> bool {
    return window
        .0
        .backend
        .try_borrow()
        .is_ok_and(|slot| slot.is_some());
}

pub fn is_native_window_open(window: &NativeWindow) -> bool {
    return window.0.exit_code.get().is_none() && is_native_window_live(window);
}

pub fn request_native_event_loop_exit(owner: &NativeEventLoop) -> bool {
    if owner.0.destroyed.get() {
        return false;
    }
    owner.0.exit_requested.set(true);
    return true;
}

pub fn request_native_window_exit(window: &NativeWindow) -> bool {
    let Ok(slot) = window.0.backend.try_borrow() else {
        return false;
    };
    return match slot.as_ref() {
        #[cfg(feature = "sdl")]
        Some(Backend::Sdl(host)) => flight_host_sdl::request_sdl_host_exit(host).is_ok(),
        #[cfg(feature = "winit")]
        Some(Backend::Winit(host)) => flight_host_winit::request_winit_host_exit(host).is_ok(),
        #[cfg(any(test, feature = "test-support"))]
        Some(Backend::Test(exit)) => {
            exit.set(true);
            true
        }
        #[cfg(not(any(test, feature = "test-support", feature = "sdl", feature = "winit")))]
        Some(_) => false,
        None => false,
    };
}

fn pump(state: &WindowState, timeout_ms: u32) -> NativePumpStatus {
    #[cfg(not(any(feature = "sdl", feature = "winit")))]
    let _ = timeout_ms;
    use NativePumpStatus::*;
    if let Some(code) = state.exit_code.get() {
        return Exit(code);
    }
    let Ok(mut slot) = state.backend.try_borrow_mut() else {
        return refuse_pump(
            &state.parent,
            "the native window is already in use by another call",
        );
    };
    let status: NativePumpStatus = match slot.as_mut() {
        #[cfg(feature = "sdl")]
        Some(Backend::Sdl(host)) => {
            match flight_host_sdl::pump_sdl_host_timeout(host, timeout_ms) {
                Ok(flight_host_sdl::SdlPumpStatus::Continue) => Continue,
                Ok(flight_host_sdl::SdlPumpStatus::Exit(code)) => Exit(code),
                Err(failure) => refuse_pump(
                    &state.parent,
                    flight_host_sdl::explain_sdl_host_failure(&failure),
                ),
            }
        }
        #[cfg(feature = "winit")]
        Some(Backend::Winit(host)) => {
            match flight_host_winit::pump_winit_host_timeout(host, timeout_ms) {
                Ok(flight_host_winit::WinitPumpStatus::Continue) => Continue,
                Ok(flight_host_winit::WinitPumpStatus::Exit(code)) => Exit(code),
                Ok(flight_host_winit::WinitPumpStatus::Unavailable) => {
                    refuse_pump(&state.parent, "the winit host is no longer live")
                }
                Err(failure) => refuse_pump(
                    &state.parent,
                    flight_host_winit::explain_winit_host_failure(&failure),
                ),
            }
        }
        #[cfg(any(test, feature = "test-support"))]
        Some(Backend::Test(exit)) => {
            if exit.get() {
                Exit(0)
            } else {
                Continue
            }
        }
        #[cfg(not(any(test, feature = "test-support", feature = "sdl", feature = "winit")))]
        Some(_) => refuse_pump(&state.parent, "no native backend is compiled in"),
        None => refuse_pump(&state.parent, "the native window was destroyed"),
    };
    if let Exit(code) = status {
        state.exit_code.set(Some(code));
        state.parent.last_exit.set(code);
    }
    return status;
}

/// Why the loop's last refused or failed pump returned `Unavailable`; `None` when none has.
pub fn get_native_event_loop_pump_failure(owner: &NativeEventLoop) -> Option<String> {
    return owner.0.pump_failure.borrow().clone();
}

/// Why the last refused or failed pump of this window's loop returned `Unavailable`.
pub fn get_native_window_pump_failure(window: &NativeWindow) -> Option<String> {
    return window.0.parent.pump_failure.borrow().clone();
}

pub fn pump_native_window(window: &NativeWindow) -> NativePumpStatus {
    pump_native_window_timeout(window, 0)
}

/// Wait once for at most timeout_ms before dispatching this turn.
pub fn pump_native_window_timeout(window: &NativeWindow, timeout_ms: u32) -> NativePumpStatus {
    let Some(_claim) = claim(&window.0.parent) else {
        return refuse_pump(&window.0.parent, describe_claim_refusal(&window.0.parent));
    };
    if !is_native_window_live(window) {
        return refuse_pump(&window.0.parent, "the native window was destroyed");
    }
    return pump(&window.0, timeout_ms);
}

pub fn pump_native_event_loop(owner: &NativeEventLoop) -> NativePumpStatus {
    pump_native_event_loop_timeout(owner, 0)
}

/// Wait once for at most timeout_ms before dispatching this turn.
pub fn pump_native_event_loop_timeout(
    owner: &NativeEventLoop,
    timeout_ms: u32,
) -> NativePumpStatus {
    let Some(_claim) = claim_native_dispatch(owner) else {
        return refuse_pump(&owner.0, describe_claim_refusal(&owner.0));
    };
    if owner.0.exit_requested.get() {
        return NativePumpStatus::Exit(0);
    }
    let windows: Vec<_> = owner
        .0
        .windows
        .borrow()
        .iter()
        .filter_map(Weak::upgrade)
        .collect();
    let mut open = false;
    let mut remaining = timeout_ms;
    for window in &windows {
        if window.exit_code.get().is_some() {
            continue;
        }
        match pump(window, std::mem::take(&mut remaining)) {
            NativePumpStatus::Continue => open = true,
            NativePumpStatus::Exit(_) => {}
            NativePumpStatus::Unavailable => return NativePumpStatus::Unavailable,
        }
    }
    if !open && !windows.is_empty() {
        return NativePumpStatus::Exit(owner.0.last_exit.get());
    }
    return NativePumpStatus::Continue;
}

impl LoopState {
    fn wait_turn(&self, timeout_ms: u32) -> Option<bool> {
        #[cfg(not(any(feature = "sdl", feature = "winit")))]
        let _ = timeout_ms;
        match self.kind {
            #[cfg(feature = "sdl")]
            NativeBackendKind::Sdl => self.sdl.borrow().as_ref()?.wait_for_events(timeout_ms),
            #[cfg(feature = "winit")]
            NativeBackendKind::Winit => self.winit.borrow().as_ref()?.wait_for_events(timeout_ms),
            #[cfg(any(test, feature = "test-support"))]
            NativeBackendKind::Test => {
                std::thread::sleep(std::time::Duration::from_millis(timeout_ms.into()));
                Some(false)
            }
        }
    }
}

/// Collect events for all windows without dispatching. Zero polls once.
/// Queued events remain pending until the corresponding window is pumped.
/// An explicit wake is consumed once. A loop with no backend yet is unavailable.
pub fn wait_native_event_loop(owner: &NativeEventLoop, timeout_ms: u32) -> NativeWaitStatus {
    use NativeWaitStatus::*;
    let Some(_claim) = claim_native_dispatch(owner) else {
        return Unavailable;
    };
    if owner.0.exit_requested.get() {
        return Ready;
    }
    for window in owner.0.windows.borrow().iter().filter_map(Weak::upgrade) {
        if window.exit_code.get().is_some() {
            continue;
        }
        let Ok(slot) = window.backend.try_borrow() else {
            return Unavailable;
        };
        let pending = match slot.as_ref() {
            #[cfg(feature = "sdl")]
            Some(Backend::Sdl(host)) => host.has_pending_events(),
            #[cfg(feature = "winit")]
            Some(Backend::Winit(host)) => host.has_pending_events(),
            #[cfg(any(test, feature = "test-support"))]
            Some(Backend::Test(exit)) => exit.get(),
            #[cfg(not(any(test, feature = "test-support", feature = "sdl", feature = "winit")))]
            Some(_) => false,
            None => false,
        };
        if pending {
            return Ready;
        }
    }
    // Ignore spurious OS turns (including events for already removed windows) without
    // extending the caller's deadline. Round up sub-millisecond remainders.
    let start = std::time::Instant::now();
    let budget = std::time::Duration::from_millis(timeout_ms.into());
    loop {
        let remaining = budget.saturating_sub(start.elapsed());
        let millis = remaining.as_nanos().div_ceil(1_000_000) as u32;
        // SDL converts milliseconds to a signed int. Split longer waits at its limit.
        let ready = owner.0.wait_turn(millis.min(i32::MAX as u32));
        match ready {
            Some(true) => return Ready,
            None => return Unavailable,
            Some(false) if start.elapsed() >= budget => return TimedOut,
            Some(false) => {}
        }
    }
}

pub fn destroy_native_window(window: &NativeWindow) -> bool {
    return destroy_native_window_with(window, || {});
}

/// Releases dependent drawing resources after all refusal checks and before backend teardown.
pub fn destroy_native_window_with(window: &NativeWindow, release: impl FnOnce()) -> bool {
    let Some(_claim) = claim(&window.0.parent) else {
        return false;
    };
    let Ok(mut slot) = window.0.backend.try_borrow_mut() else {
        return false;
    };
    if slot.is_none() {
        return false;
    }
    #[cfg(feature = "sdl")]
    if let Some(Backend::Sdl(host)) = slot.as_ref()
        && flight_host_sdl::is_sdl_host_wgpu_frame_open(host)
    {
        return false;
    }
    release();
    window
        .0
        .parent
        .windows
        .borrow_mut()
        .retain(|entry| !entry.ptr_eq(&Rc::downgrade(&window.0)));
    drop(slot.take());
    return true;
}

pub fn destroy_native_event_loop(owner: &NativeEventLoop) -> bool {
    let Some(_claim) = claim_native_dispatch(owner) else {
        return false;
    };
    if owner
        .0
        .windows
        .borrow()
        .iter()
        .any(|entry| entry.strong_count() != 0)
    {
        return false;
    }
    owner.0.destroyed.set(true);
    #[cfg(feature = "sdl")]
    drop(owner.0.sdl.borrow_mut().take());
    #[cfg(feature = "winit")]
    drop(owner.0.winit.borrow_mut().take());
    return true;
}

/// Structured failure of one window creation attempt. The diagnostic preserves the
/// original human-readable error, while stage and platform_message can be read independently.
#[derive(Debug)]
pub struct NativeWindowCreationFailure {
    pub stage: &'static str,
    pub platform_message: String,
    pub diagnostic: String,
}

impl NativeWindowCreationFailure {
    pub fn local(stage: &'static str, diagnostic: impl Into<String>) -> Self {
        Self {
            stage,
            platform_message: String::new(),
            diagnostic: diagnostic.into(),
        }
    }
}

#[cfg(feature = "sdl")]
impl From<flight_host_sdl::SdlHostFailure> for NativeWindowCreationFailure {
    fn from(failure: flight_host_sdl::SdlHostFailure) -> Self {
        use flight_host_sdl::{SdlHostFailureKind as Kind, explain_sdl_host_failure};
        let stage = match failure.kind {
            Kind::Adapter => "adapter",
            Kind::Device => "device",
            Kind::EventPump => "event-pump",
            Kind::Gamepad => "gamepad",
            Kind::GlContext => "gl-context",
            Kind::RawHandle => "raw-handle",
            Kind::RunLoop => "run-loop",
            Kind::Sdl => "sdl",
            Kind::Surface => "surface",
            Kind::Thread => "thread",
            Kind::Video => "video",
            Kind::Window => "window",
        };
        Self {
            stage,
            diagnostic: explain_sdl_host_failure(&failure),
            platform_message: failure.message,
        }
    }
}

#[cfg(feature = "winit")]
impl From<flight_host_winit::WinitHostFailure> for NativeWindowCreationFailure {
    fn from(failure: flight_host_winit::WinitHostFailure) -> Self {
        use flight_host_winit::{WinitHostFailureKind as Kind, explain_winit_host_failure};
        let stage = match failure.kind {
            Kind::Adapter => "adapter",
            Kind::Device => "device",
            Kind::EventLoop => "event-loop",
            Kind::RunLoop => "run-loop",
            Kind::Surface => "surface",
            Kind::Thread => "thread",
            Kind::Window => "window",
        };
        Self {
            stage,
            diagnostic: explain_winit_host_failure(&failure),
            platform_message: failure.message,
        }
    }
}

#[cfg(feature = "sdl")]
pub fn create_sdl_native_window(
    owner: &NativeEventLoop,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<NativeWindow, String> {
    create_sdl_native_window_detailed(owner, options).map_err(|failure| failure.diagnostic)
}

#[cfg(feature = "sdl")]
pub fn create_sdl_native_window_detailed(
    owner: &NativeEventLoop,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<NativeWindow, NativeWindowCreationFailure> {
    use flight_host_sdl::*;
    if !accepts_native_window(owner, NativeBackendKind::Sdl) {
        return Err(NativeWindowCreationFailure::local(
            "event-loop",
            "the sdl native event loop is unavailable",
        ));
    }
    let _claim = claim_native_dispatch(owner).ok_or_else(|| {
        NativeWindowCreationFailure::local("event-loop", "the native event loop is busy")
    })?;
    let mut shared = owner.0.sdl.borrow_mut();
    if shared.is_none() {
        *shared = Some(create_sdl_event_loop()?);
    }
    let host = create_sdl_event_loop_host(shared.as_ref().unwrap(), options)?;
    return Ok(register(owner, Backend::Sdl(Box::new(host))));
}

#[cfg(feature = "sdl")]
pub fn borrow_sdl_native_window(
    window: &NativeWindow,
) -> Option<std::cell::Ref<'_, flight_host_sdl::SdlHost>> {
    let slot = window.0.backend.try_borrow().ok()?;
    return std::cell::Ref::filter_map(slot, |slot| match slot.as_ref() {
        Some(Backend::Sdl(host)) => Some(host.as_ref()),
        _ => None,
    })
    .ok();
}

#[cfg(feature = "sdl")]
pub fn borrow_sdl_native_window_mut(
    window: &NativeWindow,
) -> Option<std::cell::RefMut<'_, flight_host_sdl::SdlHost>> {
    let slot = window.0.backend.try_borrow_mut().ok()?;
    return std::cell::RefMut::filter_map(slot, |slot| match slot.as_mut() {
        Some(Backend::Sdl(host)) => Some(host.as_mut()),
        _ => None,
    })
    .ok();
}

#[cfg(feature = "winit")]
pub fn create_winit_native_window(
    owner: &NativeEventLoop,
    options: &flight_host_winit::WinitHostOptions,
) -> Result<NativeWindow, String> {
    create_winit_native_window_detailed(owner, options).map_err(|failure| failure.diagnostic)
}

#[cfg(feature = "winit")]
pub fn create_winit_native_window_detailed(
    owner: &NativeEventLoop,
    options: &flight_host_winit::WinitHostOptions,
) -> Result<NativeWindow, NativeWindowCreationFailure> {
    use flight_host_winit::*;
    if !accepts_native_window(owner, NativeBackendKind::Winit) {
        return Err(NativeWindowCreationFailure::local(
            "event-loop",
            "the winit native event loop is unavailable",
        ));
    }
    let _claim = claim_native_dispatch(owner).ok_or_else(|| {
        NativeWindowCreationFailure::local("event-loop", "the native event loop is busy")
    })?;
    let mut shared = owner.0.winit.borrow_mut();
    if shared.is_none() {
        *shared = Some(create_winit_event_loop()?);
    }
    let host = create_winit_event_loop_host(shared.as_ref().unwrap(), options)?;
    return Ok(register(owner, Backend::Winit(Box::new(host))));
}

#[cfg(feature = "winit")]
pub fn borrow_winit_native_window(
    window: &NativeWindow,
) -> Option<std::cell::Ref<'_, flight_host_winit::WinitHost>> {
    let slot = window.0.backend.try_borrow().ok()?;
    return std::cell::Ref::filter_map(slot, |slot| match slot.as_ref() {
        Some(Backend::Winit(host)) => Some(host.as_ref()),
        _ => None,
    })
    .ok();
}

#[cfg(feature = "winit")]
pub fn borrow_winit_native_window_mut(
    window: &NativeWindow,
) -> Option<std::cell::RefMut<'_, flight_host_winit::WinitHost>> {
    let slot = window.0.backend.try_borrow_mut().ok()?;
    return std::cell::RefMut::filter_map(slot, |slot| match slot.as_mut() {
        Some(Backend::Winit(host)) => Some(host.as_mut()),
        _ => None,
    })
    .ok();
}

/// Runs one SDL window. A private owner stops its whole loop on callback refusal.
/// A shared owner stops only the addressed window and leaves sibling events queued.
#[cfg(feature = "sdl")]
pub fn run_sdl_native_window(
    window: &NativeWindow,
    owns_event_loop: bool,
    frame: impl FnMut(f64) -> bool,
) -> Result<(), flight_host_sdl::SdlHostFailure> {
    use flight_host_sdl::{SdlHostFailure, SdlHostFailureKind, run_sdl_host_with_access};
    let busy = || SdlHostFailure {
        kind: SdlHostFailureKind::RunLoop,
        message: "the SDL native window is unavailable or busy".to_string(),
    };
    let parent = &window.0.parent;
    let _claim = claim(parent).ok_or_else(busy)?;
    if borrow_sdl_native_window(window).is_none() {
        return Err(busy());
    }
    if window.0.exit_code.get().is_some() {
        return Ok(());
    }
    let result = run_sdl_host_with_access(
        || {
            if owns_event_loop && parent.exit_requested.get() {
                return Ok(None);
            }
            return borrow_sdl_native_window_mut(window)
                .map(Some)
                .ok_or_else(busy);
        },
        frame,
    )?;
    if let Some(code) = result {
        if !owns_event_loop || !parent.exit_requested.get() {
            window.0.exit_code.set(Some(code));
            parent.last_exit.set(code);
        }
    } else if owns_event_loop {
        parent.exit_requested.set(true);
    } else if !request_native_window_exit(window) {
        return Err(busy());
    }
    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_leaves_the_second_windows_exit_for_its_pump() {
        let owner = create_native_event_loop(NativeBackendKind::Test);
        let first = create_test_native_window(&owner).unwrap();
        let second = create_test_native_window(&owner).unwrap();
        assert_eq!(
            wait_native_event_loop(&owner, 0),
            NativeWaitStatus::TimedOut
        );
        assert!(request_native_window_exit(&second));
        assert_eq!(wait_native_event_loop(&owner, 0), NativeWaitStatus::Ready);
        assert_eq!(pump_native_window(&first), NativePumpStatus::Continue);
        assert!(is_native_window_open(&second));
        assert_eq!(wait_native_event_loop(&owner, 0), NativeWaitStatus::Ready);
        assert_eq!(pump_native_window(&second), NativePumpStatus::Exit(0));
        assert_eq!(
            wait_native_event_loop(&owner, 0),
            NativeWaitStatus::TimedOut
        );
    }

    #[test]
    fn dispatch_and_borrows_refuse_teardown_without_consuming_the_window() {
        let owner = create_native_event_loop(NativeBackendKind::Test);
        let window = create_test_native_window(&owner).unwrap();
        let claim = claim_native_dispatch(&owner).unwrap();
        assert_eq!(
            pump_native_event_loop(&owner),
            NativePumpStatus::Unavailable
        );
        assert!(!destroy_native_window(&window));
        assert!(!destroy_native_event_loop(&owner));
        assert!(create_test_native_window(&owner).is_none());
        drop(claim);
        let borrow = window.0.backend.borrow();
        assert!(!destroy_native_window_with(&window, || panic!(
            "released too soon"
        )));
        drop(borrow);
        assert!(destroy_native_window(&window));
        assert!(!destroy_native_window(&window));
        assert!(destroy_native_event_loop(&owner));
        assert!(!request_native_event_loop_exit(&owner));
    }

    #[test]
    fn only_the_last_closed_child_ends_dispatch() {
        let owner = create_native_event_loop(NativeBackendKind::Test);
        let first = create_test_native_window(&owner).unwrap();
        let second = create_test_native_window(&owner).unwrap();
        assert!(request_native_window_exit(&first));
        assert_eq!(pump_native_window(&second), NativePumpStatus::Continue);
        assert!(is_native_window_open(&first));
        assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Continue);
        assert!(!is_native_window_open(&first));
        assert!(request_native_window_exit(&second));
        assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Exit(0));
        assert!(!destroy_native_event_loop(&owner));
        drop((first, second));
        assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Continue);
        assert!(destroy_native_event_loop(&owner));
    }
}
