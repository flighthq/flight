//! Desktop window operations on the host's creator thread.
use raw_window_handle::{DisplayHandle, RawWindowHandle, WindowHandle};

#[cfg(target_os = "linux")]
mod x11;
#[cfg(target_os = "linux")]
pub use x11::PointerConstraint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum DesktopFeature {
    DisplayScale = 1,
    Move,
    Resize,
    PixelCursor,
    NotAllowedCursor,
    Theme,
    Stack,
    KeyboardGrab,
    PointerRectangle,
    Handles,
    Fullscreen,
    DropFile,
    DropText,
    Presentation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum DesktopTheme {
    Light = 1,
    Dark = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ResizeEdge {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerRectangle {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DesktopWindowMetrics {
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub display_scale: f64,
}

pub struct DesktopHandles<'a> {
    pub display: DisplayHandle<'a>,
    pub window: WindowHandle<'a>,
}

pub enum StackPosition<'a> {
    Above(&'a dyn DesktopWindow),
    Below(&'a dyn DesktopWindow),
    Back,
}

/// One platform notification. Payloads are borrowed for the duration of the callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropPart<'a> {
    Begin,
    File(&'a str),
    Text(&'a str),
    Complete,
}

/// Parts of a drop share a nonzero ID. Winit reports each file as a separate drop.
pub type DropListener = Box<dyn Fn(u64, DropPart<'_>)>;

/// Operations borrow a live host. A successful WM request can still be declined by the manager.
pub trait DesktopWindow {
    fn desktop_handles(&self) -> Option<DesktopHandles<'_>>;
    fn desktop_metrics(&self) -> Option<DesktopWindowMetrics>;
    fn desktop_theme(&self) -> Option<DesktopTheme>;
    /// Replace the window's listener. None removes it.
    fn set_theme_listener(&mut self, listener: Option<Box<dyn Fn(DesktopTheme)>>) -> bool;
    /// Replace the creator-thread listener, or pass None to remove it.
    fn set_drop_listener(&mut self, listener: Option<DropListener>) -> bool {
        let _ = listener;
        false
    }
    fn set_pixel_cursor(
        &mut self,
        rgba: &[u8],
        width: u16,
        height: u16,
        hot_x: u16,
        hot_y: u16,
    ) -> bool;
    fn set_not_allowed_cursor(&mut self) -> bool;
    fn desktop_fullscreen(&self) -> Option<bool>;
    fn set_desktop_fullscreen(&self, enabled: bool) -> bool;
    fn set_keyboard_grab(&mut self, enabled: bool) -> bool;
    fn set_pointer_rectangle(&mut self, rect: Option<PointerRectangle>) -> bool;
    fn begin_window_drag(&self, edge: Option<ResizeEdge>) -> bool {
        #[cfg(target_os = "linux")]
        if let Some(handles) = self.desktop_handles() {
            return handles.supports_x11_drag() && x11::drag(handles, edge);
        }
        false
    }
    fn stack_window(&self, position: StackPosition<'_>) -> bool {
        #[cfg(target_os = "linux")]
        if let Some(handles) = self.desktop_handles() {
            return x11::stack(handles, position);
        }
        false
    }
    fn supports_desktop_feature(&self, feature: DesktopFeature) -> bool {
        self.explain_desktop_feature(feature).is_none()
    }
    fn explain_desktop_feature(&self, feature: DesktopFeature) -> Option<&'static str>;
}

impl DesktopHandles<'_> {
    pub fn supports_x11_drag(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            return x11::supports_drag(self);
        }
        #[cfg(not(target_os = "linux"))]
        false
    }

    pub fn is_x11(&self) -> bool {
        cfg!(target_os = "linux") && matches!(self.window.as_raw(), RawWindowHandle::Xlib(_))
    }
}

#[derive(Default)]
pub struct ThemeObserver {
    previous: Option<DesktopTheme>,
    listener: Option<Box<dyn Fn(DesktopTheme)>>,
}

impl ThemeObserver {
    pub fn is_listening(&self) -> bool {
        self.listener.is_some()
    }

    pub fn listen(
        &mut self,
        current: Option<DesktopTheme>,
        listener: Option<Box<dyn Fn(DesktopTheme)>>,
    ) -> bool {
        if listener.is_some() && current.is_none() {
            return false;
        }
        self.previous = current;
        self.listener = listener;
        true
    }

    pub fn update(&mut self, theme: DesktopTheme) {
        if self.previous.replace(theme) != Some(theme)
            && let Some(listener) = &self.listener
        {
            listener(theme);
        }
    }
}

/// A thread-safe wake token. Holding it does not keep the native event loop alive.
/// Dropping the token releases it. Stop all wakers before freeing their C handle.
#[derive(Clone)]
pub struct NativeWakeHandle(std::sync::Arc<std::sync::Mutex<Option<Box<dyn Fn() -> bool + Send>>>>);

impl NativeWakeHandle {
    /// Queue a platform event, even when the creator thread is not waiting yet.
    /// Returns false if the event loop has gone away or rejected the event.
    pub fn wake(&self) -> bool {
        self.0.lock().unwrap().as_ref().is_some_and(|send| send())
    }
}

/// Creator-side owner. Serialize sender retirement with the last possible send before
/// the platform event queue is destroyed or a different loop takes its place.
pub struct NativeWakeSource(NativeWakeHandle);

impl NativeWakeSource {
    pub fn new(send: impl Fn() -> bool + Send + 'static) -> Self {
        Self(NativeWakeHandle(std::sync::Arc::new(
            std::sync::Mutex::new(Some(Box::new(send))),
        )))
    }

    pub fn handle(&self) -> NativeWakeHandle {
        self.0.clone()
    }

    pub fn close(&self) {
        self.0.0.lock().unwrap().take();
    }
}

impl Drop for NativeWakeSource {
    fn drop(&mut self) {
        self.close();
    }
}

impl DesktopFeature {
    /// Report an attempted presentation without a renderer, even if stderr is unavailable.
    pub fn warn_no_presentation() {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "Flight presentation guard: this window has no renderer; present through the caller's graphics API"
        );
    }
}
