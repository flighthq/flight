# flight-host-sdl

`flight-host-sdl` provides explicit SDL3 owners:

- `SdlEventLoop` owns the process's one SDL context, its video, gamepad and joystick subsystems,
  and its single event pump, shared by every window created on it.
- `SdlHost` owns one native window, its input devices, and optionally a GL or wgpu renderer.
- `SdlServiceHost` owns opt-in SDL core services without creating a renderer or native window.

Both owners expose borrowed capability records. Callers create an owner, borrow its capabilities,
pump it on the creating thread, and destroy it on that same thread. Capability records may be
cloned by consumers, but every operation fails closed after its owner is destroyed.

Window and service hosts allow the screen saver by default. Set the SDL hint or environment
variable `SDL_VIDEO_ALLOW_SCREENSAVER` before video initialization to choose otherwise. The first
keep-awake hold suspends the screen saver, and the last release restores its previous state.

`SdlHost` snapshots SDL's ordered native preferred locales at creation and exposes them through
`get_sdl_host_app_locale_capability`. SDL language/country pairs are returned as BCP-47 tags for
direct use with `flight-app` and as explicit locale inputs to `flight-intl`.

`get_sdl_host_cursor_backend` supplies `InteractionManager` with SDL system cursors. SDL's smaller
system-cursor set uses the nearest native resize, drag, progress, text, or prohibition shape for
each CSS-compatible cursor name; unknown custom names clear to the platform default.

SDL 3 is pinned, built from source, and statically linked. The crate is not a default workspace
member. A default workspace build, the default `flight-ffi`, and npm
builds therefore do not acquire SDL, CMake, or a C compiler.

## Desktop window operations

Import `flight_host_sdl::desktop::{DesktopWindow, DesktopFeature}` to use the host on its creator thread.
`desktop_metrics()` reads physical size and display scale together. `desktop_handles()` borrows
the display and window as tagged raw-window-handle values for the same lifetime.
Check `supports_desktop_feature(feature)` before a request. `explain_desktop_feature(feature)`
returns the reason for unavailable operations. A manager can still decline a supported request.

Set `SdlHostOptions.transparent` before creation. The default is opaque. Read the resulting
configuration with `is_sdl_host_transparent`. A transparent visual and an alpha-capable
surface allow compositing. The desktop still needs a running compositor to show the result.
SDL requests an alpha channel even for GL contexts with the default attributes and scopes
the X11 compositor hint to window creation. In C use `flight_set_sdl_host_options_transparent`
or `flight_create_sdl_native_wgpu_window_with_transparency`.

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

SDL queries read the current window flags on the creator thread. A queued change only
appears once SDL applies it. For GL, `explain_sdl_host_gl_reset_detection` reports whether
the current context supports polling without consuming a pending reset. EGL can accept
context creation while leaving reset notification disabled.

## Cargo features

The default feature set is empty. Service dependencies are optional and do not enter the default
dependency graph.

| Feature | Optional Flight dependency | Capability surface |
| --- | --- | --- |
| `audio` | `flight-media` | SDL playback device plus Flight device/mixer records |
| `clipboard` | `flight-clipboard` | SDL plain-text clipboard |
| `dialogs` | `flight-dialog`, `flight-stream` | SDL file, directory, and message dialogs |
| `filesystem` | `flight-filesystem` | filesystem rooted below caller-supplied storage |
| `gamepad` | none | windowless SDL standard/raw gamepad ingress and rumble |
| `power` | none | windowless SDL display keep-awake, counted with every other SDL owner's hold |
| `preferences` | `flight-preferences` | local storage and in-process change delivery |
| `timers` | none | monotonic pump-driven timers |
| `native-services` | all of the above | convenience aggregate |

The window/renderer API remains available with no service feature. Service code is compiled only
when at least one service feature is selected.

## Native-service lifecycle

```rust,no_run
# #[cfg(not(feature = "timers"))]
# fn main() {}
# #[cfg(feature = "timers")]
# fn main() -> Result<(), flight_host_sdl::SdlServiceFailure> {
use std::path::PathBuf;
use flight_host_sdl::{
    create_sdl_service_host, create_sdl_service_host_options,
    destroy_sdl_service_host, get_sdl_service_timer_capability,
    pump_sdl_service_host,
};

let options = create_sdl_service_host_options(
    PathBuf::from("/absolute/application-owned/sandbox"),
    "com.example.product",
);
let mut host = create_sdl_service_host(&options)?;
let timers = get_sdl_service_timer_capability(&host);
let _handle = (timers.set_timeout)(0.0, std::sync::Arc::new(|| {}));
pump_sdl_service_host(&mut host)?;
destroy_sdl_service_host(host)?;
# Ok(())
# }
```

`storage_root` must be absolute. On Unix the storage provider creates and opens it once. The owner never derives a
user home, preference, cache, or temporary directory. `preferences_namespace` must be one non-empty
path component; its UTF-8 bytes are encoded before becoming a directory name.

`SdlServiceHost` is deliberately not `Send`. `create_sdl_service_host`,
`pump_sdl_service_host`, `capture_sdl_service_audio`, and `destroy_sdl_service_host` enforce the
creator-thread contract. Capability closures contain only atomics, mutex-protected Rust state, and
queues, so producers may call them on worker threads. SDL audio, clipboard, and gamepad values
remain inside the native backing module and are touched only by the creator-thread pump.

`destroy_sdl_service_host` is the explicit teardown. It atomically marks the provider stale,
cancels timers, drops pending clipboard senders and spawned futures, clears preference subscriptions
and audio graph state, stops and drops SDL audio streams, releases the SDL audio/video/gamepad
subsystems, and finally drops SDL. `Drop` repeats the same idempotent path for unwinding. No service
uses module-global state.

`SdlServiceFailure`, `SdlServiceFailureKind`, and `explain_sdl_service_failure` describe creation,
thread, disposed, storage, namespace, and audio refusals without consulting SDL's ambient error
buffer. Flight audio handle zero is the invalid/stale sentinel;
`explain_sdl_audio_handle` documents it, and `get_sdl_service_audio_device_status` distinguishes a
pending stream, a ready stream, an SDL open/resume failure, and an unknown handle.

## Service capability table

### Gamepad

The `gamepad` feature exposes a gamepad-only `HostInputIngressCapability`, its matching
`InputIngressSource`, and a provider-bound `HostInputGamepadRumbleCapability`. SDL standard
mappings provide connect/disconnect, stick-axis, face/shoulder, D-pad, stick, back/start/guide, and
analog-trigger events. Unmapped joysticks remain visible with raw axis and button indices instead
of disappearing. Connect records preserve SDL's USB vendor and product IDs when known. Attaching
replays already connected devices before later events are delivered.

`SdlServiceHostOptions.gamepad_mappings` accepts application-owned SDL GameControllerDB rows and
applies them before enumeration. Rumble requests are queued to the creator-thread pump and work for
both standard gamepads and raw joysticks when SDL reports actuator support.

Creation initializes SDL's gamepad and event subsystems without initializing video or creating a
window. The caller must invoke `pump_sdl_service_host` once per frame on the same thread that
created the service host. That pump polls and translates native events; destroying the owner drops
open gamepad and joystick handles and makes cloned ingress/source/rumble records inert.

An event watch preserves dispatch order and timestamps, including a complete press and
release between pumps. Only the caller drains SDL's process queue. Connect and disconnect
records carry the dense Flight slot, SDL instance id for this connection, model GUID,
and physical axis, button and hat counts. The persistent device id requires a serial.
Standard buttons 18–23 are Misc1–Misc6 and 24–27 are RightPaddle1, LeftPaddle1,
RightPaddle2 and LeftPaddle2. The original indices 0–17 are unchanged.

Use `get_sdl_service_gamepad_connection` to read a slot without attaching a listener.
`get_sdl_service_gamepad_events` borrows the last pump's supplemental events. An SDL remap
on a mapped device keeps the slot. Enable `set_sdl_service_gamepad_raw_mapped` for signed raw
axis samples, button states and hat masks alongside normalized ingress. These events are
replaced at the next pump. The C and Haxe service APIs expose the same data by position
through the gamepad event count and field getters. A model id returned to C is an owned
string released with `flight_free_string`.

### Audio

Rust callers borrow the service mixer with `get_sdl_service_software_audio_mixer` and use
`flight_media_mixer::register_software_audio_effect_processor`. C callers use the creator-thread service
handle with `flight_is_sdl_service_audio_effect_registered`, `flight_register_sdl_service_audio_effect_processor`
and `flight_set_sdl_service_audio_builtin_enabled`. Registration changes affect future chains on this service.
Existing chains keep their processors until the next set or destruction. Setting the same ordered
kinds again with unchanged registrations and device rate updates each running processor in place.

A C callback receives interleaved stereo samples, frame count, private scratch storage in floats, scratch
length and sample rate. The optional final registration argument, `update_fn`, receives a borrowed
array of parameter floats, its length, the same scratch pointer and length, and the sample rate.
It runs once with zeroed scratch on creation and again on matching sets between render blocks.
The parameter order follows the descriptor fields.

| Descriptor | Parameters |
| --- | --- |
| Filter | filter type as a number, frequency, gain, Q |
| Delay | damping, delay time, feedback, left delay time, mix, right delay time |
| Reverb | damping, decay time, mix, pre-delay |
| Compressor | attack, knee, ratio, release, threshold |
| Other | empty |

Both callbacks must work in place without allocating, blocking, retaining pointers or reentering
the mixer. Keep their code loaded until service destruction. A NULL process callback removes a
factory. Enabling a built-in restores its default factory.

Native Haxe exposes `flight.HostSdlServices.registerSdlServiceAudioEffectProcessor`.
On hxcpp, pass native functions with the generated `SdlServicesHostProcessCallback` and
`SdlServicesHostUpdateCallback` signatures. On HashLink the callback handles carry native
function addresses. Never pass managed closures into the real-time audio thread. Pass null
for both callbacks to unregister the effect kind.

| Contract slot | Filled | Backing and lifecycle |
| --- | --- | --- |
| `HostAudioCapabilities.codec` | no | codec ownership remains in `flight-audio` |
| `device` | yes when SDL audio initializes | numeric Flight handles own copied planar buffers, sources, and one SDL F32 stereo playback stream per device |
| `device.fade_source_gain` | no | callers use the required immediate gain setter |
| `mixer` | yes when SDL audio initializes | Flight-owned master/bus gain, pan, sample-linear bus fades, and source routing feed the SDL callback |
| `stream` | yes when SDL audio initializes | stream sources queue interleaved PCM in the shared software mixer and mix beside clips through the same gain, pan and routing |

`create_device` allocates a pending logical device and queues SDL stream creation. Pumping changes
its status to `Ready` or `Failed`. `resume_device` is also queued. `destroy_device` invalidates its
buffers, sources, graphs, and buses exactly once and queues the native stream drop. Source-ended
listeners are never called from SDL's audio thread; the callback queues them and the creator-thread
pump delivers each listener at most once.

`capture_sdl_service_audio` runs the exact mixer routine used by SDL and returns interleaved stereo
F32 samples. It provides deterministic mixer-to-capture parity with SDL's dummy driver when no
hardware exists. Device time is rendered stereo frame count divided by sample rate, in seconds.
Start offsets and region durations are seconds; mixer fade durations are milliseconds, matching the
owning capability calls.

The honest mismatch is spatial audio: `HostAudioDeviceCapability` exposes scalar pan but no
position, listener, distance, cone, or doppler fields. This host therefore implements stereo pan,
not positional audio. Buffers with one or two channels are meaningful; additional channels have no
portable channel-layout contract and are not mixed into the stereo SDL device.

### Clipboard

| `HostClipboardCapabilities` leaf | Filled | Reason |
| --- | --- | --- |
| `text` | yes when SDL video clipboard support initializes | queued SDL get/has/set; clear writes empty text |
| `change` | yes when SDL events initialize | `ClipboardUpdate` marks a pending change, dispatched on the creator-thread pump |
| `bookmark` | no | SDL has no portable bookmark format carrying both URL and title |
| `formats`, `image` | no | SDL core supplies raw MIME bytes; Flight needs UTF-8 and image data-URL conversion plus owned multi-format publication, which this provider has yet to implement |

Clipboard futures settle only after `pump_sdl_service_host` handles their command. Destroying the
owner drops pending senders, so futures refuse instead of hanging. The dummy video driver test uses
SDL's own clipboard implementation and requires no user interaction.

### Dialogs

| `HostDialogCapabilities` leaf | Filled | Reason |
| --- | --- | --- |
| `directory_open`, `file_open`, `file_save` | yes when SDL video initializes | SDL picker callbacks deliver selections and native paths |
| `message` | yes when SDL video initializes | SDL buttons with Enter and Escape mappings; requests for a checkbox or a parent window are refused |
| `image_open`, `photo_capture`, `prompt`, `video_capture` | no | their image/media or text-entry result shapes exceed the SDL core pickers |

The creator-thread pump opens queued dialogs. File and directory pickers use SDL's asynchronous
callbacks. Open, save and directory options forward `title` and `starting_directory` to
the platform picker. A save request joins its plain `default_name` to that directory when both
are supplied. These hints grant no access and individual picker backends may ignore them.
Message boxes block the pump until dismissed. Picker results retain ordered selections
and report cancellation separately from failure. Android content URIs do not carry native path
authority and cannot produce a native path handle. Filters require explicit filename extensions.
Destroying the service owner settles queued and in-flight provider futures. SDL does not offer a
portable way to dismiss a picker already displayed.

### Spawn

`get_sdl_service_spawn_capability` borrows the service host's executor. Its provider identity
matches the timer capability from the same host. Any thread can enqueue a future. Only the creator
thread polls it, during `pump_sdl_service_host` after timer callbacks. A pump polls each ready
future at most once, without waiting for pending tasks. Work enqueued by a task and self-wakes
are picked up on a later pump. Destroying or dropping the host drops queued and pending futures.
Submitting through a cloned capability after shutdown drops the future immediately.

### Timers

| Operation | Filled | Units and execution |
| --- | --- | --- |
| `now_ms` | yes | wall-clock milliseconds since the Unix epoch |
| `set_timeout` | yes | negative and `NaN` delay become zero milliseconds |
| `set_interval` | yes | delays below one millisecond, including `NaN`, become one millisecond |
| `TimerHandle.cancel` | yes | atomic, idempotent cancellation |

Scheduling uses a monotonic clock and caps delays at one year. Callbacks are never inline. Pumping
takes one due snapshot, updates interval deadlines, releases the timer lock, and then invokes callbacks
that have not been cancelled. A callback may cancel itself or schedule another timer; a
new zero-delay timer waits for the next pump. Teardown cancels and removes every remaining timer.

### Filesystem

| `HostFileSystemCapability` member | Filled |
| --- | --- |
| `append_text_file`, `can_access_file`, `copy` | yes |
| `directory_exists`, `file_exists`, `make_directory` | yes |
| `read_binary_file`, `read_binary_file_range`, `read_text_file` | yes |
| `read_directory`, `read_directory_recursive` | yes |
| `remove_directory`, `remove_file`, `rename`, `stat_file` | yes |
| `write_binary_file`, `write_file_atomic`, `write_text_file` | yes |
| `get_file_system_usage` | no; the source record requires a quota and portable SDL/std APIs provide none |
| `open_file_read_stream`, `open_file_write_stream` | no; this owner does not fabricate Flight stream semantics around blocking files |

Paths are relative to the open `storage_root` directory. On Unix, directory-relative operations
use rustix. Traversal opens each component without following symlinks. Absolute paths and parent
components are refused. The root itself cannot be removed. The filesystem and preferences leaves
are absent on platforms without this backend. Returned directory
paths remain sandbox-relative. Missing files produce the capability's `None`/`false` sentinel where
the record has one. Atomic writes use a same-directory temporary file and rename. Operations never consult user directories. The filled future operations check for cancellation
before I/O and return ready futures. Recursive directory reads also check between directories.

### Preferences

| `HostPreferencesCapabilities` leaf | Filled | Backing |
| --- | --- | --- |
| `local` | yes | one encoded file per encoded key below `storage_root/preferences/<namespace>` |
| `change` | yes | in-process set/remove/clear subscriptions with idempotent release and destroy |
| `persistence_query`, `persistence_request` | no | persistence permission records belong to `flight-permissions` |

Keys are encoded and never interpreted as paths, so separators and `..` remain ordinary key text.
Writes use same-directory temporary files and rename. Enumeration is lexically stable. Stale local
capabilities return `RuntimeUnavailable`; destroying the change leaf clears subscribers once and
does not disable local storage.

## C service host

Build `flight-ffi` with `host-sdl-services` and define `FLIGHT_HOST_SDL_SERVICES` before
including `flight_ffi.h`. Create the service owner on SDL's main thread with an absolute storage
root and a preferences namespace. The capability tokens are borrowed from that owner and used
with the existing Flight C consumers. Pump the owner on its creator thread to complete queued
work. Destroy it on the same thread to invalidate its tokens and settle pending requests.

The strict-C service fixture checks gamepad attachment and pumping, clipboard completion, teardown,
and rejection of stale, wrong-thread, and wrong-kind tokens.

## Shared event loop and windows

SDL keeps one event queue per process, so one `SdlEventLoop` (`create_sdl_event_loop`) serves every
window. `create_sdl_event_loop_host(&event_loop, &options)` opens one window host on it, with its
own capabilities, renderer and per-window event queue. The first window pump in a turn drains SDL's
queue and routes each event to the window it names; an event naming no window (quit, app
lifecycle, devices, displays) reaches every live window. `pump_sdl_host` then dispatches only that
host's events, so a window's close request ends only that window, and the host can be destroyed
while the loop's other windows keep pumping and rendering.

Each window holds the shared loop as well, so the loop may be released with
`destroy_sdl_event_loop` before or after any of its windows: SDL shuts down when the loop and every
one of its windows are gone. A second loop, or a single-call host, is refused while any of them is
live.

`create_sdl_host(&options)` is exactly a private `create_sdl_event_loop` followed by one
`create_sdl_event_loop_host`, so single-window callers need no loop of their own.

## Window and renderer capabilities

`SdlHost` continues to expose the window, app-loop, lifecycle, screen query, surface resize,
six input-ingress attachments, and exactly one selected renderer leaf. The aggregate GL and wgpu
getters always exist; only the selected context leaf and device exist. SDL video/event/window and
GPU objects stay in the non-`Send` native owner. Capability closures queue window work and retain
only snapshots and shared provider state.

`get_sdl_host_shell_external_capability` opens a URL already approved by `flight-shell`'s explicit
per-call scheme policy with SDL's system-handler operation. SDL launch refusal, a stale host, or a
foreign-thread call reports `operation-failed`; unsupported shell operations remain absent.

The wgpu surface is dropped before the SDL window whose raw handles it uses. GL hosts request
desktop core GL 3.3 on Windows/Linux and core 4.1 forward-compatible GL on macOS. The window host
supports standard and raw input, rumble and host-local mappings. Supplemental raw events and
connection metadata belong to the windowless service.
`SdlHostOptions.gamepad_mappings` is applied before device enumeration. Gamepad and joystick handles
remain open until disconnect. Shutdown marks the provider dead before clearing listeners and then
releases renderer, input, event, window, subsystem, and SDL objects in dependency order.

The window selects its wgpu compositing mode at creation. Canvas configuration, attachment
and backing-size changes preserve that selection.

### Window targets, fullscreen, pointer lock and attachment

The host mints one resize, fullscreen and pointer-lock target, each naming its own window.
`HostElementFullscreenCapability` (SDL window fullscreen) and `HostInputPointerLockCapability`
(SDL relative mouse mode) accept only those targets. A request queues like other window work
and settles on the pump that applies it. Its outcome reflects SDL's window state, not just
whether the request was accepted. On X11, fullscreen is carried out by a window manager: with
none running, the window keeps its size and the request settles `false`.
Fullscreen subscriptions report deduplicated SDL enter/leave transitions and applied requests.

`HostWindowAttachCapability` binds an app window to the host's own `NativeWindowHandle`. Any
other handle is refused, and one app window holds the attachment at a time. Closing it through
the window lifecycle capability detaches it. A `Host`-owned window stays open, and a
`Flight`-owned window closes and ends the loop.

Open platform gap: adopting a native window created outside the host (an `HWND`, `NSWindow`,
X11 window or Wayland surface from another toolkit) is not supported. The winit host provides
none of these capabilities.

## C window host

The C header's `FLIGHT_HOST_SDL` section uses one SDL window handle for both backends. Existing
`flight_create_sdl_host_options` selects GL. Use `flight_create_sdl_host_wgpu_options` to select
WGPU and the same `flight_create_sdl_host` to open the window. Before opening a GL window, call
`flight_set_sdl_host_options_stencil(options, true)` when vector path clipping needs an 8-bit
stencil buffer; the setter rejects WGPU options because that backend owns its depth-stencil
attachment.

`flight_create_sdl_host_on_native_event_loop(event_loop, options)` opens the same GL or WGPU host
as one window of a caller-owned `flight_create_sdl_native_event_loop`. Every window of that loop
shares one SDL context and event queue and receives only its own window events. Such a host pumps
and exits only its own window, so one window can close and be destroyed while the others keep
running. `flight_pump_native_event_loop` pumps every open window of the loop, and
`flight_is_native_window_open` reports a window whose close was accepted. The caller destroys every
window, then the loop, which outlives its windows.

The window lends its surface, WGPU capability and device, input source and ingress, lifecycle,
app-loop and window capabilities. These tokens are valid on the creator thread until the host is
destroyed. Use the host's canonical WGPU render target with the WGPU begin/end pass API.
End an open WGPU frame before destroying the SDL window. Teardown requested during a frame or a
pump/run callback leaves the host live for a later retry.

## Native prerequisites and focused gate

The pinned `sdl3` `build-from-source-static` feature needs CMake, a C compiler, and make or Ninja.
Linux windowed builds need the platform SDL development libraries; display-backed wgpu tests also
need a Vulkan loader/driver. The service gate is headless and selects SDL's dummy audio/video
drivers itself:

```sh
cargo test -p flight-host-sdl --features gamepad --test sdl_gamepad_service_test
cargo test -p flight-host-sdl --features native-services --test sdl_services_test
cargo run -p cargo-flight-lint -- check --crate flight-host-sdl --deny-warnings
cargo clippy -p flight-host-sdl --all-targets --features native-services --no-deps -- -D warnings
```

The service test uses a unique repository-local temporary root, deletes it on success, and never
touches user data. It covers filled and omitted slots, worker-thread producers with creator-thread
pumping, spawn wake and shutdown behavior, timer units/cancellation/reentrancy, traversal and
symlink refusal, preference namespace
encoding, stale capability refusal, SDL dummy-device creation, exact sample order, mixer gain/pan,
fade units, source completion, and repeated teardown.

## Android surface lifetime

Use the SDL activity's event thread to create and pump the host. Finish each WGPU
frame before pumping. Background events release the WGPU presentation surface
and pause scheduled frames. A pending frame prevents suspension and leaves the
event queued for a retry. After SDL reports foreground entry, Flight reads the
new ANativeWindow from SDL and configures it against the original adapter and
device. A borrowed native-window descriptor expires on background entry.
Re-query it after foreground entry. SDL owns the window and the native handle.

An app presenting through the separate caller-WGPU C API must suspend its own
context before the native window goes away. Call
`flight_suspend_caller_wgpu_surface`, then on return to the foreground pass
the fresh descriptor and positive pixel dimensions to
`flight_rebind_caller_wgpu_surface`. Keep the new window live through the next
successful suspension or context destruction.

## Caller-owned presentation

Set `options.render_backend = SdlHostRenderBackend::None` before creating the window.
Flight still pumps input, tracks size and display scale, and exposes the window and display
handles. The caller owns drawing and presentation. No GL context or wgpu surface is created.
Query `DesktopFeature::Presentation` before requesting a Flight render target.

In C, call `flight_set_sdl_host_options_render_backend(options, 2)` before
`flight_create_sdl_host`. Query feature 14 with `flight_supports_native_window_feature`
on the borrowed window from `flight_get_sdl_host_native_window`.

## Sharing GL objects

Before opening another GL window on the same event loop, set
`options.gl_share_with = first.gl_share_source()`. The reference is weak and names a specific
context even if a different window is current. Check `second.shares_gl_objects()` before using the
first context's textures, programs or buffers. A missing, expired or refused source leaves the
window usable with independent objects. Replacing a lost context also starts it unshared.

In C, call `flight_set_sdl_host_options_gl_share_with(options, first)` before
`flight_create_sdl_host_on_native_event_loop`, then check `flight_sdl_host_shares_gl_objects(second)`.
Pass NULL as the source to clear the request.
