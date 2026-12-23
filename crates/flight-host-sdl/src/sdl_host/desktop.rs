//! flight-compiler: rust-only
use super::*;
use flight_host_platform_native::desktop::*;

impl DesktopWindow for SdlHost {
    fn desktop_handles(&self) -> Option<DesktopHandles<'_>> {
        Some(DesktopHandles {
            display: self.display_handle().ok()?,
            window: self.window_handle().ok()?,
        })
    }
    fn desktop_metrics(&self) -> Option<DesktopWindowMetrics> {
        let window = self.native.window.as_ref()?;
        let (width_pixels, height_pixels) = window.size_in_pixels();
        Some(DesktopWindowMetrics {
            width_pixels,
            height_pixels,
            display_scale: window.display_scale().into(),
        })
    }
    fn desktop_theme(&self) -> Option<DesktopTheme> {
        self.native.video.as_ref()?;
        match VideoSubsystem::get_system_theme() {
            sdl3::video::SystemTheme::Light => Some(DesktopTheme::Light),
            sdl3::video::SystemTheme::Dark => Some(DesktopTheme::Dark),
            _ => None,
        }
    }
    fn set_theme_listener(&mut self, listener: Option<Box<dyn Fn(DesktopTheme)>>) -> bool {
        self.theme_observer.listen(self.desktop_theme(), listener)
    }
    fn set_drop_listener(&mut self, listener: Option<DropListener>) -> bool {
        if !self.supports_desktop_feature(DesktopFeature::DropFile) {
            return false;
        }
        self.drop_listener = listener;
        true
    }
    fn set_pixel_cursor(
        &mut self,
        rgba: &[u8],
        width: u16,
        height: u16,
        hot_x: u16,
        hot_y: u16,
    ) -> bool {
        if !self.state.is_alive_on_creator_thread()
            || hot_x >= width
            || hot_y >= height
            || rgba.len() as u64 != 4 * u64::from(width) * u64::from(height)
        {
            return false;
        }
        let mut pixels = rgba.to_vec();
        let Ok(surface) = sdl3::surface::Surface::from_data(
            &mut pixels,
            width.into(),
            height.into(),
            u32::from(width) * 4,
            sdl3::pixels::PixelFormat::RGBA32,
        ) else {
            return false;
        };
        let Ok(cursor) = Cursor::from_surface(surface, hot_x.into(), hot_y.into()) else {
            return false;
        };
        self.drain_commands();
        cursor.set();
        self.native.cursor = Some(cursor);
        if let Some(sdl) = &self.native.sdl {
            sdl.mouse().show_cursor(true);
        }
        true
    }
    fn set_not_allowed_cursor(&mut self) -> bool {
        if !self.state.is_alive_on_creator_thread() {
            return false;
        }
        let Ok(cursor) = Cursor::from_system(sdl3::mouse::SystemCursor::No) else {
            return false;
        };
        self.drain_commands();
        cursor.set();
        self.native.cursor = Some(cursor);
        if let Some(sdl) = &self.native.sdl {
            sdl.mouse().show_cursor(true);
        }
        true
    }
    fn desktop_fullscreen(&self) -> Option<bool> {
        self.state
            .window_flag(sdl3::sys::video::SDL_WINDOW_FULLSCREEN)
    }
    fn set_desktop_fullscreen(&self, enabled: bool) -> bool {
        self.state.apply_fullscreen(enabled)
    }
    fn set_keyboard_grab(&mut self, enabled: bool) -> bool {
        self.native
            .window
            .as_mut()
            .is_some_and(|window| window.set_keyboard_grab(enabled))
    }
    fn set_pointer_rectangle(&mut self, rect: Option<PointerRectangle>) -> bool {
        let Some(window) = self.native.window.as_ref() else {
            return false;
        };
        // SDL's X11 mouse rectangle can accept a request without constraining server-side motion.
        #[cfg(target_os = "linux")]
        if let (Ok(display), Ok(window)) = (sdl_display_handle(window), sdl_window_handle(window)) {
            let handles = DesktopHandles { display, window };
            if handles.is_x11() {
                return self.pointer_constraint.apply(handles, rect);
            }
        }
        let bounds = match rect {
            Some(r)
                if r.width > 0
                    && r.height > 0
                    && r.width <= i32::MAX as u32
                    && r.height <= i32::MAX as u32 =>
            {
                Some(Rect::new(r.x, r.y, r.width, r.height))
            }
            Some(_) => return false,
            None => None,
        };
        window.set_mouse_rect(bounds).is_ok()
    }
    fn explain_desktop_feature(&self, feature: DesktopFeature) -> Option<&'static str> {
        use DesktopFeature::*;
        if !self.state.is_alive_on_creator_thread() {
            return Some("SDL window is unavailable on this thread");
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
            Presentation if self.state.backend == SdlHostRenderBackend::None => {
                Some("Flight presentation is disabled for a window with no renderer")
            }
            Move | Resize
                if self
                    .desktop_handles()
                    .is_some_and(|h| h.is_x11() && !h.supports_x11_drag()) =>
            {
                Some("The X11 window manager does not advertise _NET_WM_MOVERESIZE")
            }
            Handles if self.desktop_handles().is_none() => {
                Some("SDL has no native window and display handles")
            }
            Move | Resize | Stack if !self.desktop_handles().is_some_and(|h| h.is_x11()) => {
                Some("SDL window manager operation requires X11")
            }
            Theme if self.desktop_theme().is_none() => Some("SDL reports no system theme"),
            _ => None,
        }
    }
}

impl ProviderState {
    pub(super) fn apply_fullscreen(&self, enabled: bool) -> bool {
        if !self.is_alive_on_creator_thread() {
            return false;
        }
        let window = self.window_address as *mut sdl3::sys::video::SDL_Window;
        // SAFETY: only the live window's creator thread reaches SDL. A null display mode selects borderless fullscreen.
        let applied = unsafe {
            sdl3::sys::video::SDL_SetWindowFullscreenMode(window, std::ptr::null())
                && sdl3::sys::video::SDL_SetWindowFullscreen(window, enabled)
        };
        if applied {
            unsafe {
                sdl3::sys::video::SDL_SyncWindow(window);
            }
        }
        let actual = self.window_flag(sdl3::sys::video::SDL_WINDOW_FULLSCREEN);
        if let Some(value) = actual {
            self.set_fullscreen(value);
        }
        applied && actual == Some(enabled)
    }
}
