//! flight-compiler: rust-only
use super::*;
use flight_host_platform_native::desktop::*;
use winit::window::{CustomCursor, ResizeDirection, Theme};

impl DesktopWindow for WinitHost {
    fn desktop_handles(&self) -> Option<DesktopHandles<'_>> {
        Some(DesktopHandles {
            display: self.display_handle().ok()?,
            window: self.window_handle().ok()?,
        })
    }
    fn desktop_metrics(&self) -> Option<DesktopWindowMetrics> {
        let window = self.application.state.window()?;
        let size = window.inner_size();
        Some(DesktopWindowMetrics {
            width_pixels: size.width,
            height_pixels: size.height,
            display_scale: window.scale_factor(),
        })
    }
    fn desktop_theme(&self) -> Option<DesktopTheme> {
        self.application.state.window()?.theme().map(theme)
    }
    fn set_theme_listener(&mut self, listener: Option<Box<dyn Fn(DesktopTheme)>>) -> bool {
        self.application
            .theme_observer
            .listen(self.desktop_theme(), listener)
    }
    fn set_pixel_cursor(
        &mut self,
        rgba: &[u8],
        width: u16,
        height: u16,
        hot_x: u16,
        hot_y: u16,
    ) -> bool {
        let Some(window) = self.application.state.window() else {
            return false;
        };
        let Ok(event_loop) = self.event_loop.event_loop.try_borrow() else {
            return false;
        };
        let Some(event_loop) = event_loop.as_ref() else {
            return false;
        };
        let Ok(source) = CustomCursor::from_rgba(rgba.to_vec(), width, height, hot_x, hot_y) else {
            return false;
        };
        window.set_cursor(event_loop.create_custom_cursor(source));
        self.application
            .state
            .cursor_hidden
            .store(false, Ordering::Release);
        self.application.state.apply_cursor_visibility(&window);
        true
    }
    fn set_not_allowed_cursor(&mut self) -> bool {
        if self.application.state.window().is_none() {
            return false;
        }
        get_winit_host_cursor_backend(self).set_cursor(Some("not-allowed"));
        true
    }
    fn desktop_fullscreen(&self) -> Option<bool> {
        Some(self.application.state.window()?.fullscreen().is_some())
    }
    fn set_desktop_fullscreen(&self, enabled: bool) -> bool {
        self.application.state.request_fullscreen(enabled)
            && self.desktop_fullscreen() == Some(enabled)
    }
    fn begin_window_drag(&self, edge: Option<ResizeEdge>) -> bool {
        let feature = if edge.is_some() {
            DesktopFeature::Resize
        } else {
            DesktopFeature::Move
        };
        if !self.supports_desktop_feature(feature) {
            return false;
        }
        let Some(window) = self.application.state.window() else {
            return false;
        };
        let Some(edge) = edge else {
            return window.drag_window().is_ok();
        };
        window
            .drag_resize_window(match edge {
                ResizeEdge::NorthWest => ResizeDirection::NorthWest,
                ResizeEdge::North => ResizeDirection::North,
                ResizeEdge::NorthEast => ResizeDirection::NorthEast,
                ResizeEdge::East => ResizeDirection::East,
                ResizeEdge::SouthEast => ResizeDirection::SouthEast,
                ResizeEdge::South => ResizeDirection::South,
                ResizeEdge::SouthWest => ResizeDirection::SouthWest,
                ResizeEdge::West => ResizeDirection::West,
            })
            .is_ok()
    }
    fn set_keyboard_grab(&mut self, enabled: bool) -> bool {
        #[cfg(target_os = "linux")]
        if let Some(handles) = self.desktop_handles() {
            return handles.grab_x11_keyboard(enabled);
        }
        false
    }
    fn set_pointer_rectangle(&mut self, rect: Option<PointerRectangle>) -> bool {
        #[cfg(target_os = "linux")]
        if let (Ok(display), Ok(window)) = (self.display_handle(), self.window_handle()) {
            return self
                .pointer_constraint
                .borrow_mut()
                .apply(DesktopHandles { display, window }, rect);
        }
        false
    }
    fn explain_desktop_feature(&self, feature: DesktopFeature) -> Option<&'static str> {
        use DesktopFeature::*;
        if self.application.state.window().is_none() {
            return Some("winit window is unavailable");
        }
        #[cfg(target_os = "linux")]
        if feature == PointerRectangle
            && self
                .desktop_handles()
                .is_some_and(|h| h.is_x11() && !h.supports_x11_pointer_rectangle())
        {
            return Some("X11 pointer confinement requires XFixes regions");
        }
        match feature {
            Move | Resize
                if self
                    .desktop_handles()
                    .is_some_and(|h| h.is_x11() && !h.supports_x11_drag()) =>
            {
                Some("The X11 window manager does not advertise _NET_WM_MOVERESIZE")
            }
            Handles if self.desktop_handles().is_none() => {
                Some("winit has no native window and display handles")
            }
            KeyboardGrab | PointerRectangle | Stack
                if !self.desktop_handles().is_some_and(|h| h.is_x11()) =>
            {
                Some("winit operation requires an X11 window")
            }
            Theme if self.desktop_theme().is_none() => Some("winit reports no system theme"),
            Resize if cfg!(target_os = "macos") => {
                Some("winit cannot start interactive resize on macOS")
            }
            _ => None,
        }
    }
}

pub(super) fn theme(value: Theme) -> DesktopTheme {
    match value {
        Theme::Light => DesktopTheme::Light,
        Theme::Dark => DesktopTheme::Dark,
    }
}
