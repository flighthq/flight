//! flight-compiler: rust-only

use std::sync::Arc;

use flight_app::{
    AppWindow, attach_app_window_render_context_observer, detach_app_window_render_context_observer,
};
use flight_entity::Ref;
use flight_signals::emit_signal;
use flight_surface::{HostGlCapability, SurfaceRef};

/// Forwards the host's GL context ingress to the window's loss and restoration signals.
pub fn attach_window_render_context(
    host_gl: &HostGlCapability,
    win: &Ref<AppWindow>,
    surface: &SurfaceRef,
) {
    // Release the previous host subscription before subscribing again, as the source does.
    detach_app_window_render_context_observer(win);
    let on_lost = Arc::downgrade(win);
    let on_restored = on_lost.clone();
    let release = (host_gl.subscribe)(
        surface,
        Arc::new(move || {
            if let Some(win) = on_lost.upgrade() {
                let signal = win.read().unwrap().on_render_context_lost.clone();
                emit_signal(&signal, &());
            }
        }),
        Arc::new(move || {
            if let Some(win) = on_restored.upgrade() {
                let signal = win.read().unwrap().on_render_context_restored.clone();
                emit_signal(&signal, &());
            }
        }),
    );
    attach_app_window_render_context_observer(win, release);
}

/// Releases the host's GL context subscription for the window.
pub fn detach_window_render_context(win: &Ref<AppWindow>) {
    detach_app_window_render_context_observer(win);
}
