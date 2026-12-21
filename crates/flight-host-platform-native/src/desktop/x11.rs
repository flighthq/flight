use super::*;
use raw_window_handle::RawDisplayHandle;
use std::ptr::null_mut;
use x11_dl::xlib::*;

fn parts(handles: &DesktopHandles<'_>) -> Option<(*mut Display, Window)> {
    let (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(window)) =
        (handles.display.as_raw(), handles.window.as_raw())
    else {
        return None;
    };
    Some((display.display?.as_ptr().cast(), window.window))
}

pub(super) fn drag(handles: DesktopHandles<'_>, edge: Option<ResizeEdge>) -> bool {
    let (Some((display, window)), Ok(x)) = (parts(&handles), Xlib::open()) else {
        return false;
    };
    // SAFETY: the borrowed handles keep the display and window live for these synchronous calls.
    unsafe {
        let (mut root, mut child, mut rx, mut ry, mut wx, mut wy, mut mask) = (0, 0, 0, 0, 0, 0, 0);
        if (x.XQueryPointer)(
            display, window, &mut root, &mut child, &mut rx, &mut ry, &mut wx, &mut wy, &mut mask,
        ) == 0
            || mask & Button1Mask == 0
        {
            return false;
        }
        let atom = (x.XInternAtom)(display, c"_NET_WM_MOVERESIZE".as_ptr(), 1);
        if atom == 0 {
            return false;
        }
        let mut data = ClientMessageData::new();
        data.as_longs_mut().copy_from_slice(&[
            rx.into(),
            ry.into(),
            edge.map_or(8, |v| v as _),
            1,
            1,
        ]);
        let mut event = XEvent {
            client_message: XClientMessageEvent {
                type_: ClientMessage,
                serial: 0,
                send_event: 1,
                display,
                window,
                message_type: atom,
                format: 32,
                data,
            },
        };
        (x.XUngrabPointer)(display, CurrentTime);
        let sent = (x.XSendEvent)(
            display,
            root,
            0,
            SubstructureNotifyMask | SubstructureRedirectMask,
            &mut event,
        );
        (x.XFlush)(display);
        sent != 0
    }
}

// A reparenting WM stacks root children, not the client windows nested inside them.
fn frame(x: &Xlib, display: *mut Display, mut window: Window) -> Option<(Window, Window)> {
    loop {
        let (mut root, mut parent, mut children, mut count) = (0, 0, null_mut(), 0);
        // SAFETY: XQueryTree supplies the allocated child list and the parent on the live display.
        unsafe {
            if (x.XQueryTree)(
                display,
                window,
                &mut root,
                &mut parent,
                &mut children,
                &mut count,
            ) == 0
            {
                return None;
            }
            if !children.is_null() {
                (x.XFree)(children.cast());
            }
        }
        if parent == root {
            return Some((window, root));
        }
        if parent == 0 {
            return None;
        }
        window = parent;
    }
}

pub(super) fn stack(handles: DesktopHandles<'_>, position: StackPosition<'_>) -> bool {
    let (Some((display, window)), Ok(x)) = (parts(&handles), Xlib::open()) else {
        return false;
    };
    let Some((target, root)) = frame(&x, display, window) else {
        return false;
    };
    // SAFETY: only initialized fields selected by the mask are read.
    let mut changes: XWindowChanges = unsafe { std::mem::zeroed() };
    changes.stack_mode = if matches!(position, StackPosition::Above(_)) {
        Above
    } else {
        Below
    };
    let mut mask = CWStackMode;
    if let StackPosition::Above(peer) | StackPosition::Below(peer) = position {
        let Some((other, id)) = peer.desktop_handles().as_ref().and_then(parts) else {
            return false;
        };
        if other != display {
            return false;
        }
        let Some((sibling, parent)) = frame(&x, display, id) else {
            return false;
        };
        if parent != root || sibling == target {
            return false;
        }
        changes.sibling = sibling;
        mask |= CWSibling;
    }
    // SAFETY: both frames are siblings on the borrowed window's display.
    unsafe {
        (x.XConfigureWindow)(display, target, mask as _, &mut changes);
        (x.XFlush)(display);
    }
    true
}

impl DesktopHandles<'_> {
    pub fn grab_x11_keyboard(&self, enabled: bool) -> bool {
        let (Some((display, window)), Ok(x)) = (parts(self), Xlib::open()) else {
            return false;
        };
        // SAFETY: use the host's connection so keyboard events reach its event queue.
        unsafe {
            if enabled {
                return (x.XGrabKeyboard)(
                    display,
                    window,
                    1,
                    GrabModeAsync,
                    GrabModeAsync,
                    CurrentTime,
                ) == GrabSuccess;
            }
            (x.XUngrabKeyboard)(display, CurrentTime);
            (x.XFlush)(display);
        }
        true
    }
}

fn pointer_shapes(display: *mut Display) -> Option<x11_dl::xfixes::Xlib> {
    let fixes = x11_dl::xfixes::Xlib::open().ok()?;
    let (mut major, mut minor) = (2, 0);
    // SAFETY: the caller borrows the host display. Both version outputs are writable.
    let available = unsafe { (fixes.XFixesQueryVersion)(display, &mut major, &raw mut minor) };
    (available != 0 && major >= 2).then_some(fixes)
}

impl DesktopHandles<'_> {
    pub fn supports_x11_pointer_rectangle(&self) -> bool {
        parts(self)
            .and_then(|(display, _)| pointer_shapes(display))
            .is_some()
    }
}

#[derive(Default)]
pub struct PointerConstraint(Option<Window>);

impl PointerConstraint {
    pub fn apply(&mut self, handles: DesktopHandles<'_>, rect: Option<PointerRectangle>) -> bool {
        let (Some((display, window)), Ok(x)) = (parts(&handles), Xlib::open()) else {
            return false;
        };
        // SAFETY: the input-only child belongs to this live window. X destroys it with its parent.
        unsafe {
            if let Some(r) = rect {
                if r.width == 0
                    || r.height == 0
                    || r.width > 65535
                    || r.height > 65535
                    || i16::try_from(r.x).is_err()
                    || i16::try_from(r.y).is_err()
                {
                    return false;
                }
                let Some(fixes) = pointer_shapes(display) else {
                    return false;
                };
                let child = (x.XCreateWindow)(
                    display,
                    window,
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    0,
                    0,
                    InputOnly as _,
                    null_mut(),
                    0,
                    null_mut(),
                );
                // The bounding shape confines motion. An empty input shape keeps the parent
                // under the pointer, so SDL never releases the grab on a child crossing.
                const SHAPE_INPUT: i32 = 2;
                let empty = (fixes.XFixesCreateRegion)(display, null_mut(), 0);
                (fixes.XFixesSetWindowShapeRegion)(display, child, SHAPE_INPUT, 0, 0, empty);
                (fixes.XFixesDestroyRegion)(display, empty);
                (x.XMapWindow)(display, child);
                if (x.XGrabPointer)(
                    display,
                    window,
                    1,
                    (PointerMotionMask | ButtonPressMask | ButtonReleaseMask) as _,
                    GrabModeAsync,
                    GrabModeAsync,
                    child,
                    0,
                    CurrentTime,
                ) != GrabSuccess
                {
                    (x.XDestroyWindow)(display, child);
                    return false;
                }
                if let Some(old) = self.0.replace(child) {
                    (x.XDestroyWindow)(display, old);
                }
            } else if let Some(old) = self.0.take() {
                (x.XUngrabPointer)(display, CurrentTime);
                (x.XDestroyWindow)(display, old);
            }
            (x.XFlush)(display);
        }
        true
    }
}

// The presence of an atom alone also holds on a bare display after an earlier WM exited.
pub(super) fn supports_drag(handles: &DesktopHandles<'_>) -> bool {
    let (Some((display, _)), Ok(x)) = (parts(handles), Xlib::open()) else {
        return false;
    };
    let RawDisplayHandle::Xlib(handle) = handles.display.as_raw() else {
        return false;
    };
    // SAFETY: the Xlib display is borrowed for this call. Format 32 is returned as native longs.
    unsafe {
        let root = (x.XRootWindow)(display, handle.screen);
        let supported = (x.XInternAtom)(display, c"_NET_SUPPORTED".as_ptr(), 1);
        let drag = (x.XInternAtom)(display, c"_NET_WM_MOVERESIZE".as_ptr(), 1);
        if supported == 0 || drag == 0 {
            return false;
        }
        let (mut kind, mut format, mut n, mut after, mut data) = (0, 0, 0, 0, null_mut());
        let result = (x.XGetWindowProperty)(
            display,
            root,
            supported,
            0,
            4096,
            0,
            XA_ATOM,
            &mut kind,
            &mut format,
            &mut n,
            &mut after,
            &mut data,
        );
        if data.is_null() {
            return false;
        }
        let found = result == 0
            && kind == XA_ATOM
            && format == 32
            && std::slice::from_raw_parts(data.cast::<Atom>(), n as usize).contains(&drag);
        (x.XFree)(data.cast());
        found
    }
}
