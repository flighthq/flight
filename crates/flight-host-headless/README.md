# flight-host-headless

`flight-host-headless` is Flight's existing native offscreen WGPU path. It opens a real WGPU adapter
and device without creating a native window, supplies a fixed-size windowless surface, and renders
through the same `WgpuScreenRenderTarget` path as a window host. The caller explicitly opens passes,
submits frames, and requests readback; this crate owns no event loop, pump, sleep, or `main` function.

## Current offscreen contract

The host owns the WGPU device it opens. `create_headless_host_surface` creates a drawable backed by
one internal RGBA texture, and `create_headless_host_render_target` composes that surface with a
capture-enabled screen render target. After `submit_wgpu_frame`,
`create_bitmap_from_headless_screen_render_target` blocks until the captured frame can be returned as
an owned RGBA `Bitmap` or the optional timeout expires.

This is the current ownership boundary:

- The caller controls every update, render pass, frame submission, and readback call.
- Flight selects the WGPU adapter and owns the device, queue, surface texture, and capture buffer.
- The returned bitmap owns copied RGBA pixels; callers may retain or transfer those pixels freely.
- The backing WGPU texture is internal and cannot currently be borrowed or taken by the caller.
- Destroying the host stops it from lending new carriers. Existing render states and targets keep
  their own device shares and remain valid until they are destroyed or dropped.

Consequently, the crate already covers embedding systems that composite copied pixels. It does not
cover importing a caller-owned WGPU device or exporting a caller-owned texture. A surface created
from a caller-supplied native window is a separate host-acquisition path rather than an extension of
this windowless owner.

## Rust composition

The explicit path is:

1. Create a `HeadlessHost` with `create_headless_host`.
2. Borrow its `WgpuDevice` and build the required render state.
3. Create a capture-enabled target with `create_headless_host_render_target`.
4. Call `begin_wgpu_frame`, open and close the required render passes, and call
   `submit_wgpu_frame`.
5. Match the returned target's `WgpuRenderTarget::Screen` value and pass that screen target to
   `create_bitmap_from_headless_screen_render_target`.
6. Destroy render resources, then call `destroy_headless_host` when no new carriers are needed.

Adapter selection is explicit in `HeadlessHostOptions`. `explain_headless_host` reports why no
acceptable adapter or device could be opened, and
`explain_headless_screen_render_target_read_back` reports readback failures.

## C composition

Build `flight-ffi` with the `host-headless` feature and define `FLIGHT_HOST_HEADLESS` before including
`flight_ffi.h`. The corresponding C path uses
`flight_create_headless_host`, `flight_get_headless_host_wgpu_device`,
`flight_create_headless_host_render_target`, the ordinary WGPU frame and render-pass functions, and
`flight_create_bitmap_from_headless_screen_render_target`.

Host, device, surface, and target values on the C surface are opaque registry tokens. The host owns
the carriers it lends, and `flight_destroy_headless_host` invalidates those lent tokens. Unknown,
stale, forged, or other-family tokens fail closed. Headless host calls have no creator-thread
affinity; the FFI registry serializes host access, while readback blocks only the calling thread.
