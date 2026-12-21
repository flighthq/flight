//! flight-compiler: rust-only

use super::ProviderState;
use std::sync::atomic::{AtomicBool, Ordering};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConfigureWindowAux,
    ConnectionExt, EventMask, InputFocus, MapState, StackMode, Visibility,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

// Focus, resize and occlusion are not guaranteed to accompany an X11 state change.
// A separate client can select notifications without consuming winit's own event queue.
pub(super) struct X11WindowState {
    connection: RustConnection,
    id: u32,
    root: u32,
    active_window: Atom,
    supported: Atom,
    focus_pending: AtomicBool,
    opacity: Atom,
    wm_state: Atom,
    net_wm_state: Atom,
}

pub(super) fn observe_x11_window(window: &Window) -> Option<X11WindowState> {
    let id = match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok()?,
        RawWindowHandle::Xcb(handle) => handle.window.get(),
        _ => return None,
    };
    let (connection, _) = x11rb::connect(None).ok()?;
    let root = connection.query_tree(id).ok()?.reply().ok()?.root;
    let active_window = connection
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let supported = connection
        .intern_atom(false, b"_NET_SUPPORTED")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let opacity = connection
        .intern_atom(false, b"_NET_WM_WINDOW_OPACITY")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let wm_state = connection
        .intern_atom(false, b"WM_STATE")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let net_wm_state = connection
        .intern_atom(false, b"_NET_WM_STATE")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let attributes = ChangeWindowAttributesAux::new().event_mask(
        EventMask::STRUCTURE_NOTIFY
            | EventMask::PROPERTY_CHANGE
            | EventMask::VISIBILITY_CHANGE
            | EventMask::EXPOSURE,
    );
    connection
        .change_window_attributes(id, &attributes)
        .ok()?
        .check()
        .ok()?;
    return Some(X11WindowState {
        connection,
        id,
        root,
        active_window,
        supported,
        focus_pending: AtomicBool::new(false),
        opacity,
        wm_state,
        net_wm_state,
    });
}

pub(super) fn refresh_x11_window(observer: &X11WindowState, state: &ProviderState) {
    let mut mapping_or_icon_changed = false;
    let mut net_state_changed = false;
    let mut unmapping = false;
    let mut reparented = false;
    let mut synchronized = false;
    let mut covered = false;
    loop {
        let event = match observer.connection.poll_for_event() {
            Ok(Some(event)) => event,
            Ok(None) if (mapping_or_icon_changed || covered) && !synchronized => {
                // Drain through a reply before publishing WM_STATE. Mapping notifications
                // can trail a property change in the same WM operation, and ReparentWindow
                // can split its implicit Unmap, Reparent, Map across socket reads.
                synchronized = true;
                if observer.connection.sync().is_ok() {
                    continue;
                }
                break;
            }
            _ => break,
        };
        // Only the contiguous implicit sequence is transient. A standalone unmap or a
        // rapid hide/show must still report the hide, even if both arrive in this pump.
        if unmapping {
            match event {
                Event::ReparentNotify(_) if !reparented => {
                    reparented = true;
                    continue;
                }
                Event::MapNotify(_) if reparented => {
                    // Mapping the new parent over the client can briefly cover it before
                    // ReparentWindow. The remapped child gets its own VisibilityNotify.
                    covered = false;
                    unmapping = false;
                    continue;
                }
                _ => {
                    report_mapping(state, false);
                    unmapping = false;
                }
            }
        }
        if covered && !matches!(&event, Event::UnmapNotify(_)) {
            report_occlusion(state, true);
            covered = false;
        }
        match event {
            Event::VisibilityNotify(visibility) => {
                if visibility.state == Visibility::FULLY_OBSCURED {
                    covered = true;
                    synchronized = false;
                } else {
                    report_occlusion(state, false);
                }
            }
            Event::UnmapNotify(_) => {
                unmapping = true;
                reparented = false;
                synchronized = false;
                mapping_or_icon_changed = true;
            }
            Event::MapNotify(_) => {
                report_mapping(state, true);
                mapping_or_icon_changed = true;
            }
            Event::Expose(expose)
                if expose.count == 0 && state.visible_reported.load(Ordering::Acquire) =>
            {
                state.notify_expose();
            }
            Event::PropertyNotify(property) => {
                mapping_or_icon_changed |= property.atom == observer.wm_state;
                net_state_changed |= property.atom == observer.net_wm_state;
            }
            _ => {}
        }
    }
    if unmapping {
        report_mapping(state, false);
    }
    if covered {
        report_occlusion(state, true);
    }
    observer.apply_pending_focus();
    // A manager can send _NET_WM_STATE before unmapping. Reading WM_STATE on
    // that earlier notification can see a later value ahead of its mapping events.
    if mapping_or_icon_changed || net_state_changed {
        let minimized = if mapping_or_icon_changed {
            observer
                .is_iconic()
                .unwrap_or_else(|| state.minimized.load(Ordering::Acquire))
        } else {
            state.minimized.load(Ordering::Acquire)
        };
        state.report_window_state(minimized);
    }
}

fn report_occlusion(state: &ProviderState, occluded: bool) {
    state.occluded.store(occluded, Ordering::Release);
    state.refresh_visibility();
}

fn report_mapping(state: &ProviderState, shown: bool) {
    state.shown.store(shown, Ordering::Release);
    state.refresh_visibility();
}

impl X11WindowState {
    pub(super) fn has_alpha_visual(&self) -> bool {
        self.connection
            .get_geometry(self.id)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|geometry| geometry.depth == 32)
    }

    // ICCCM WM_STATE is a pair: the state followed by an icon window ID.
    // A missing property means withdrawn or unmanaged. The EWMH hidden hint
    // alone does not establish that the manager iconified this window.
    pub(super) fn is_iconic(&self) -> Option<bool> {
        const ICONIC_STATE: u32 = 3;
        let reply = self
            .connection
            .get_property(false, self.id, self.wm_state, self.wm_state, 0, 1)
            .ok()?
            .reply()
            .ok()?;
        return Some(reply.value32().and_then(|mut values| values.next()) == Some(ICONIC_STATE));
    }

    pub(super) fn request_focus(&self) {
        self.focus_pending.store(true, Ordering::Release);
        self.apply_pending_focus();
    }

    pub(super) fn cancel_focus(&self) {
        self.focus_pending.store(false, Ordering::Release);
    }

    fn apply_pending_focus(&self) {
        if !self.focus_pending.load(Ordering::Acquire) {
            return;
        }
        let connection = &self.connection;
        let Ok(cookie) = connection.get_window_attributes(self.id) else {
            return;
        };
        if !matches!(cookie.reply(), Ok(reply) if reply.map_state == MapState::VIEWABLE)
            || !self.focus_pending.swap(false, Ordering::AcqRel)
        {
            return;
        }
        // Visibility in winit can still be pending after the server maps the window.
        // Only ask a WM for activation if it advertises that protocol on this screen.
        let managed = connection
            .get_property(
                false,
                self.root,
                self.supported,
                AtomEnum::ATOM,
                0,
                u32::MAX,
            )
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|reply| {
                reply
                    .value32()
                    .is_some_and(|mut atoms| atoms.any(|atom| atom == self.active_window))
            });
        if managed {
            let request = ClientMessageEvent::new(
                32,
                self.id,
                self.active_window,
                [1, x11rb::CURRENT_TIME, 0, 0, 0],
            );
            let _ = connection.send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                request,
            );
        } else {
            let _ = connection.configure_window(
                self.id,
                &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
            );
            let _ = connection.set_input_focus(InputFocus::PARENT, self.id, x11rb::CURRENT_TIME);
        }
        let _ = connection.flush();
    }

    pub(super) fn set_opacity(&self, opacity: f32) {
        use x11rb::protocol::xproto::PropMode;
        let id = self.id;
        let value = (f64::from(opacity.clamp(0.0, 1.0)) * f64::from(u32::MAX)).round() as u32;
        if let Ok(cookie) = self.connection.change_property32(
            PropMode::REPLACE,
            id,
            self.opacity,
            AtomEnum::CARDINAL,
            &[value],
        ) {
            let _ = cookie.check();
        }
    }
}
