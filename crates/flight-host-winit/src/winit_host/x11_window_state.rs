//! flight-compiler: rust-only

use super::ProviderState;
use std::sync::atomic::Ordering;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, ChangeWindowAttributesAux, ConnectionExt, EventMask, Visibility,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

// Focus, resize and occlusion are not guaranteed to accompany an X11 state change.
// A separate client can select notifications without consuming winit's own event queue.
pub(super) struct X11WindowState {
    connection: RustConnection,
    id: u32,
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
        opacity,
        wm_state,
        net_wm_state,
    });
}

pub(super) fn refresh_x11_window(observer: &X11WindowState, state: &ProviderState) {
    let mut changed = false;
    let mut unmapping = false;
    let mut reparented = false;
    let mut synchronized = false;
    let mut covered = false;
    loop {
        let event = match observer.connection.poll_for_event() {
            Ok(Some(event)) => event,
            Ok(None) if (unmapping || covered) && !synchronized => {
                // ReparentWindow generates Unmap, Reparent, Map in one server request. If the
                // socket split that sequence, drain through a reply before deciding it was a hide.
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
                changed = true;
            }
            Event::MapNotify(_) => {
                report_mapping(state, true);
                changed = true;
            }
            Event::Expose(expose)
                if expose.count == 0 && state.visible_reported.load(Ordering::Acquire) =>
            {
                state.notify_expose();
            }
            Event::PropertyNotify(property) => {
                changed |=
                    property.atom == observer.wm_state || property.atom == observer.net_wm_state;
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
    // A withdrawn window can still have NormalState. Never infer iconification from unmap.
    if changed {
        state.refresh_window_state();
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
    pub(super) fn set_opacity(&self, opacity: f32) {
        use x11rb::protocol::xproto::{AtomEnum, PropMode};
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
