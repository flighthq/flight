//! flight-compiler: rust-only

use super::ProviderState;
use std::sync::atomic::Ordering;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{Atom, ChangeWindowAttributesAux, ConnectionExt, EventMask};
use x11rb::rust_connection::RustConnection;

// Focus, resize and occlusion are not guaranteed to accompany an X11 state change.
// A separate client can select notifications without consuming winit's own event queue.
pub(super) struct X11WindowState {
    connection: RustConnection,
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
    let attributes = ChangeWindowAttributesAux::new()
        .event_mask(EventMask::STRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE);
    connection
        .change_window_attributes(id, &attributes)
        .ok()?
        .check()
        .ok()?;
    return Some(X11WindowState {
        connection,
        wm_state,
        net_wm_state,
    });
}

pub(super) fn refresh_x11_window(observer: &X11WindowState, state: &ProviderState) {
    let mut mapped = None;
    let mut changed = false;
    // Apply the final mapping in this batch. A host hide/show already reported synchronously
    // must not be repeated when the server later acknowledges both requests.
    while let Ok(Some(event)) = observer.connection.poll_for_event() {
        match event {
            Event::MapNotify(_) => mapped = Some(true),
            Event::UnmapNotify(_) => mapped = Some(false),
            Event::PropertyNotify(property)
                if property.atom == observer.wm_state || property.atom == observer.net_wm_state =>
            {
                changed = true;
            }
            _ => {}
        }
    }
    if let Some(shown) = mapped {
        state.shown.store(shown, Ordering::Release);
        state.refresh_visibility();
    }
    // A withdrawn window can still have NormalState. Never infer iconification from unmap.
    if changed || mapped.is_some() {
        state.refresh_window_state();
    }
}
