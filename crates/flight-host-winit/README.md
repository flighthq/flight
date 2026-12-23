# flight-host-winit

`flight-host-winit` is Flight's native winit 0.30 host. By default it owns one window, its wgpu
surface and device, and its event loop. An application borrows the host's capability records; it never builds
those records itself. The crate is a workspace member but is intentionally outside the workspace
`default-members`, so a root `cargo build` does not compile winit.

All host verbs and all borrowed capabilities must be used on the thread that called
`create_winit_host`. There is no module-level state or process singleton, but winit allows exactly
one event loop per process: a second `create_winit_host`, including one after `destroy_winit_host`,
fails with `WinitHostFailureKind::EventLoop` ("EventLoop can't be recreated"). Create one host per
process and keep it for the process lifetime.

## Desktop window operations

Import `flight_host_winit::desktop::{DesktopWindow, DesktopFeature}` to use the host on its creator thread.
`desktop_metrics()` reads physical size and display scale together. `desktop_handles()` borrows
the display and window as tagged raw-window-handle values for the same lifetime.
Check `supports_desktop_feature(feature)` before a request. `explain_desktop_feature(feature)`
returns the reason for unavailable operations. A manager can still decline a supported request.

Set `WinitHostOptions.transparent` before creation. The default is opaque. Read the resulting
configuration with `is_winit_host_transparent`. A transparent visual and an alpha-capable
surface allow compositing. The desktop still needs a running compositor to show the result.
In C use `flight_create_winit_native_window_with_transparency` or
`flight_create_winit_host_with_transparency`.

For a C `FlightNativeWindow`, use `flight_supports_native_window_feature` and
`flight_explain_native_window_feature`. Free a returned explanation with `flight_free_string`.
The native descriptor borrows its handles. Cursor pixels are copied from packed RGBA8.
A theme listener receives changes during event processing and is removed by passing NULL.
Pass a resize edge or None for a move while the primary button is down. On X11 the window
manager must advertise `_NET_WM_MOVERESIZE`. Stacking operates on X11 frame windows on the
same display without a focus request.

## Synchronous window queries

Before pumping events, borrow the window focus, fullscreen, state and geometry capabilities.
Pass them with an app window to `get_window_focus_state`, `get_window_fullscreen_state`,
`get_window_minimized_state`, `get_window_maximized_state` and `get_window_screen_id`. These reads leave
the app window unchanged. The screen id uses the same one-based numbering as `ScreenInfo.id`.
A platform can withhold a value, for example before a compositor assigns the window a monitor.
Rust returns `None` for unavailable values. C and native Haxe use −1 for an unavailable
boolean (0 for false, 1 for true) and NaN for an unavailable screen id.

## Destroy and held capabilities

`destroy_winit_host` revokes access to the wgpu surface and native window and pumps pending native
window destruction. If a frame is open, its acquired texture keeps the surface and window alive
until that frame is retired. A host dropped without `destroy_winit_host` releases its resources the
same way. When `run_winit_host` returns, its consumed loop has already released the host's window
reference.

Capability records cloned out of the host stay valid values after destroy, and every one of them
fails closed: window verbs do nothing, `get_bounds` leaves its output untouched, `request_frame`
returns handle 0 and never schedules, `is_supported` is false, `create` and `attach_surface` return
`None`, and `acquire` returns an error. Acquisitions and surface contexts held past destroy reach
the surface only through a liveness check and skip their frames. The native-window, input-source
and surface handles carry an identity token, not the window, so retaining them cannot keep the
window alive. A `WgpuDevice` clone keeps the GPU device itself alive, which is safe without a
surface.

## Capability table

| Contract | Filled | Borrowed getter | Notes |
| --- | --- | --- | --- |
| `HostWindowCapabilities.appearance` | yes | `get_winit_host_window_appearance_capability` | title, RGBA icon pixels and Linux X11 compositor opacity |
| `focus` | yes | `get_winit_host_window_focus_capability` | focus request |
| `fullscreen` | yes | `get_winit_host_window_fullscreen_capability` | borderless fullscreen on the current monitor |
| `geometry` | yes | `get_winit_host_window_geometry_capability` | bounds, position, size, centering, move/resize subscriptions |
| `lifecycle` | yes | `get_winit_host_window_lifecycle_capability` | open/configure, close, close-request subscription |
| `size_constraints` | yes | `get_winit_host_window_size_constraints_capability` | minimum/maximum inner size and resizability |
| `state` | yes | `get_winit_host_window_state_capability` | maximize, minimize, restore |
| `visibility` | yes | `get_winit_host_window_visibility_capability` | show/hide, occlusion and X11 map/unmap notifications |
| `z_order` | yes | `get_winit_host_window_z_order_capability` | normal/always-on-top |
| `attach`, `attention`, `content_protection`, `hierarchy`, `progress`, `shadow`, `shell` | no | — | no coherent portable one-window implementation in this host |
| `CursorBackend` | yes | `get_winit_host_cursor_backend` | CSS-compatible system cursors for `InteractionManager`; unknown custom names fall back to the platform default |
| `HostElementFullscreenCapability` | yes | `get_winit_host_element_fullscreen_capability`, `get_winit_host_fullscreen_target` | the canonical host-window target supports request/exit and native transition reports |
| `HostAppLocaleCapability` | yes | `get_winit_host_app_locale_capability` | creation-time BCP-47 snapshot from `LANGUAGE`, then `LC_ALL`/`LC_MESSAGES`/`LANG`; empty when the process exposes none |
| `HostAppLoopCapability` | yes | `get_winit_host_app_loop_capability` | monotonic `now`; request/cancel callbacks run at pump and run frame points |
| `HostLifecycleCapability` | yes | `get_winit_host_lifecycle_capability` | active/inactive/background plus resumed/suspended/focus notifications |
| `HostScreenCapabilities.query` | yes | `get_winit_host_screen_query_capability` | monitor enumeration, current monitor, scale factor, tracked cursor position; on Wayland no monitor is marked primary because winit reports no current monitor there |
| screen change/details/permission | no | — | winit exposes no portable permission or monitor-change subscription |
| `HostShellExternalCapability` | yes | `get_winit_host_shell_external_capability` | opens a policy-approved URL through `xdg-open`, macOS `open`, or the Windows shell; launch refusal reports `operation-failed` |
| `HostInputIngressCapability` | yes | `get_winit_host_input_ingress_capability` | keyboard, pointer/touch, relative pointer, wheel, and committed/composing text (IME is allowed while a text attachment is active); gamepad ingress is absent |
| `HostSurfaceCapabilities.display` | yes | `get_winit_host_surface_display_capability` | logical display-size requests |
| `HostSurfaceCapabilities.resize` | yes | `get_winit_host_surface_resize_capability` | backing-size reconfiguration |
| `HostWgpuCapability` | yes | `get_winit_host_wgpu_capability` | immediate acquisition, surface attachment and live extent; the nearest supported attached alpha mode survives canvas configuration and native resize |

The host owns exactly one window, so the window capabilities act on it whatever `AppWindow` record
the caller passes.

`create_winit_host_surface` returns an owned clone of the host's one canonical `SurfaceRef`; callers
may release their clone independently. `get_winit_host_wgpu_device` returns an optional device reference.
All capability and device borrows remain valid only while the `WinitHost` remains alive, and every
filled leaf carries the same provider identity as the host's surface and device.

The host chooses a non-sRGB presentation format when the adapter offers one. Resize and scale-factor
events update the live presentation extent and reconfigure the surface. A zero-sized (minimized)
window keeps its last valid surface configuration and reports a zero live extent, so Flight skips
presentation until a nonzero resize arrives. Flight's render-target code reconfigures and retries on
the frame after an outdated or lost acquisition.

## Input translation

Keyboard records follow the web host's DOM conventions and its key-code tables exactly: `code` is the
DOM code (`MetaLeft`/`MetaRight` for winit's Super keys), `key` is the DOM key value for every winit
named key, and `key_code` comes from the physical code, then a single character, then the logical
key, as the web host derives it. A modifier key's own keydown reports that modifier held and its
keyup reports it released. winit 0.30 exposes no lock-key state, so `caps_lock` and `num_lock` are
always false.

Text ingress follows DOM input semantics. IME is allowed on the window while at least one text
attachment is active and disallowed when the last one is released; composition (`Ime::Preedit`)
goes to `text_edit` and committed text to `text_input`. Key text containing control characters, or
typed with Ctrl (without Alt, so AltGr text still commits) or Meta held, is not committed.

Wheel records carry the pointer position and DOM signs: `delta_y` is positive for wheel-down and
`delta_x` positive for scrolling right, in lines or pixels as winit reports them.

winit has no gamepad API, so this host reports gamepad ingress as absent: its gamepad attachment is
an inert release handle and never probes the sink. Native SDL service hosts may provide gamepads
independently without adding SDL to this window provider.

## Pump and run

The C ABI exposes the event loop and native window as separate creator-thread owners so an embedder
can pump explicitly and keep presentation caller-driven. The older `flight_create_winit_host`
single-call API remains available as a compatibility owner over that same explicit loop/window
pair; it does not install a process-global or thread-local routing registry.

`pump_winit_host` is the primitive for Windows, Linux, macOS and Android. It uses a zero-duration
winit pump and returns `WinitPumpStatus`; after the event loop has been consumed it returns
`Unavailable`, whose diagnostic points callers to `run_winit_host`.

Winit documents pump mode as unavailable on Web and iOS. It also warns that macOS rendering outside
the synchronous redraw callback can show resize artifacts and that the macOS global application is
stopped between pumps. The blocking `run_winit_host` path is therefore the portable choice where
the OS must own the loop or live-resize behavior matters. Pump and run both execute scheduled
`HostAppLoopCapability::request_frame` callbacks at the host frame point.

## Example

The Rust pump example opens a window with two rectangles and a sprite:

```sh
cargo run -p flight-host-winit --example pump
```

Pointer motion drags the red rectangle and Escape closes the window. Set
`FLIGHT_WINIT_EXAMPLE_FRAMES` to a positive frame count for an unattended run. The Rust render path
picks up a moved node only after `invalidate_node_local_transform`, so the example's `scene.rs`
invalidates each move explicitly.

## Android NativeActivity

Build the app as a Rust cdylib with a NativeActivity manifest. Set the activity's
`android.app.lib_name` metadata to the library basename. The Android target enables
winit's NativeActivity backend. Supply the entry point in the app library.

```rust,ignore
use flight_host_winit::android::{AndroidApp, run_android_activity};
use flight_host_winit::create_winit_host_options;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let options = create_winit_host_options("Flight", 800.0, 600.0, true);
    run_android_activity(app, options, |host, services| {
        // Create the renderer once from the host's surface and WGPU capabilities.
        // Retain the renderer and services in the frame closure.
        move |_time| true
    }).expect("Android event loop");
}
```

Initialization runs on the first resume. Finish or discard each acquired frame
before returning. Suspension releases presentation and reports Background.
Resume configures a new surface against the existing adapter and device before
reporting Active. Incompatible replacements return a surface error. The runner
owns the event loop, so the app does not pump it separately.

Use `services.assets` for GET requests such as `asset:///images/icon.png` with
`NetResponseType::ArrayBuffer` or Text. Paths are literal APK asset names.
`services.keyboard` requests soft input visibility. Success means the request
was issued. Android decides whether an IME appears.

## X11 window state

On Linux, an X11 window observes mapping and window manager property changes on a
separate connection. The host drains those notifications when pumped or before
the blocking loop waits. Host hide/show requests and external mapping changes
both report visibility when X11 confirms the transition. A mapped window that
X11 temporarily unmaps and remaps during reparenting stays logically visible.
The same connection delivers expose notifications after the corresponding show.
The window manager's
state determines whether the window is minimized, even when another window
holds focus. Other platforms retain winit's native notifications.

Run `FLIGHT_X11_WM_TEST=1 cargo test -p flight-host-winit --test x11_window_state_test`
on a fresh X11 display with an EWMH window manager and xdotool. Repeat on separate
displays with Openbox, Fluxbox and IceWM. The test checks the server's map state
and WM_STATE before comparing visibility, state and expose notifications.
Use `FLIGHT_X11_WM_TEST=bare` on Xvfb without a window manager to exercise
reparenting into a new parent and back to the root.

### Desktop messages

`get_winit_host_message_dialog` lends the message and confirmation provider.
Polling its future displays the dialog and blocks until dismissal. On Linux this requires
`zenity` on PATH. macOS uses the system dialog through `osascript` and Windows uses
`MessageBoxW`. Linux and macOS accept custom affirmative and cancel labels, while
Windows uses standard buttons. The affirmative button is the default. Parent windows,
checkboxes and other button layouts return an error. An abort before display prevents
launch. An abort during display takes effect after dismissal.

File, save and directory pickers can be supplied by an independent SDL service owner
alongside the winit window. The service pump forwards title and starting-directory hints.

## Caller-owned presentation

Set `options.render_backend = WinitHostRenderBackend::None` before creating the window.
Flight still pumps input, tracks size and display scale, and exposes the window and display
handles. The caller owns drawing and presentation. No GL context or wgpu surface is created.
Query `DesktopFeature::Presentation` before requesting a Flight render target.

In C, call `flight_set_winit_host_options_render_backend(options, 2)` before
`flight_create_winit_host_from_options`. Query feature 14 with `flight_supports_native_window_feature`
on the borrowed window from `flight_get_winit_host_native_window`.

In this mode `get_winit_host_wgpu_device` returns `None` until you call
`host.request_offscreen_device()` (C `flight_request_winit_host_offscreen_device`).
The host caches the device. Requesting it leaves presentation disabled.
