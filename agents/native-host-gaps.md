# Native host gaps found by an adapter

**Status: approved scope, 2026-12-12.** The owner approved the capability and defect work below. The
adaptation questions listed last are **not** approved; they are under discussion and nothing here
authorizes them.

## Where this comes from

An adapter built on Flight 0.7.0 carries 62 source patches against Flight, plus hand-written C and
HashLink glue for the functions those patches add. It cannot depend on a stock Flight build until the
list is empty. Read as evidence, the patches say three things: a native host lacks a capability Flight
already defines or should define, a renderer or layout routine has a defect, or the adapter wants a
behaviour Flight deliberately does not have.

The first two are Flight's. This document is the scope for them.

The patches are evidence of need, not material to apply. Build each item in Flight's own
architecture: read what the patch shows is missing, then design it here. To look at one, clone
`https://github.com/openfl/openfl-flight` at `11e7b0e` into a directory outside this repository; the
patches are under `native/` and `scripts/`. Copy nothing in, and name no patch in a commit, comment or
identifier.

## Rules for every item

- **Check for an existing capability first.** Flight already defines many of these (`power` keep-awake,
  `app` window events and file drop, `textinput` composition, `screen`, `keyboard`). Where the
  capability exists, the work is a native provider for it on `flight-host-sdl` and `flight-host-winit`.
  Add to a contract only where nothing covers the need, and then in Rust and TypeScript together.
- **No inherent methods bolted onto a host.** The patches add `SdlHost::on_file_drop`,
  `WinitHost::set_window_icon` and similar. In Flight these are host capabilities taken as arguments,
  per the [explicit dependency model](explicit-dependency-model.md).
- **Each host provides what it provides.** A capability one windowing library cannot supply is reported
  absent on that host, with an `explain*` answer. `flight-host-winit` stays free of SDL.
- **Reachable from C.** Every capability and event here must be on the public C surface, so a binding
  generator produces it and no consumer writes glue. Add a strict-C proof for each group.
- **Defects get a failing-first test** at the level the defect lives, on every backend that has it.
- **Tree-shaking holds.** Anything optional stays separately importable; report `npm run size` where a
  TypeScript package changes.
- Decide, record the decision in status, and continue. Do not route questions to the principal. Record
  in status anything found already done, and anything judged not to be a defect, with the reason.

## A. Native host capabilities

### A1. Windows

On both hosts unless the library cannot do it:

- set the window icon from RGBA pixels;
- enumerate display modes and select one for exclusive fullscreen;
- report fullscreen state changes, including ones the user or the system makes;
- deliver file paths dropped on the window;
- deliver window notifications: shown, hidden, moved, minimised, maximised, restored, focus gained and lost;
- relative mouse mode (pointer lock) with raw motion deltas;
- system cursor shapes, on winit as on SDL;
- request user attention (taskbar or dock notice);
- read back the last presented frame on the winit host.

### A2. Text input

- composition events carry the selection range within the composing text, not only the text;
- the application can set the rectangle the candidate window should avoid.

### A3. Input

- a signal when the pointer leaves the window surface, so a hovered node can receive pointer-out. The
  web host already has the DOM event to derive it from; supply it on the three hosts consistently;
- touch contacts carry device identifier, pressure and contact size where the host reports them, and a
  touch is not also reported as a mouse pointer;
- the SDL gamepad service must work beside another owner of the SDL event queue. It currently takes the
  event pump for itself, which fails when an SDL window host, or a second library in the same process,
  already has it. It observes gamepad events without owning the pump, and keeps its explicit per-frame
  update.

### A4. Graphics

- GL context loss on the SDL host: request a reset-notifying context where the driver allows it, detect
  loss, and report it through the same signal the web host uses for a lost WebGL context. A driver that
  refuses the request still gets a working context.

### A5. Power

- a native provider for the existing `power` keep-awake capability, holding the display awake for as
  long as the acquisition lives.

### A6. Audio

- queued PCM: a source the application feeds with generated samples, with a callback or signal when it
  needs more. This goes on `flight-host-audio-mixer`, so every device host gets it;
- suspend and resume the audio device.

## B. Text

- **Letter spacing is applied twice.** The shaper's width already includes tracking and layout adds it
  again per character. Fix in `textlayout` and check all four TypeScript renderers and the three Rust
  ones draw glyphs at the positions layout computed.
- **Justified text** must not treat its last line, or a line ending in a hard break, as justified, and
  wrapping must agree with the measured widths.
- **Host font metrics.** Layout uses approximate ascent and descent from the format. Let the host text
  capability supply the real font's values when it has them, with the current approximation as the
  fallback.
- **System font style.** When a family is requested in bold or italic and the system has that face,
  choose it; fall back to the regular face with synthesis only when it does not.
- **Canvas text with registered fonts.** The native canvas host must draw text in a font the
  application registered, not only in system fonts.

## C. Defects

Each of these was observed by the adapter on 0.7.0. Reproduce first; if it does not reproduce, say so.

- closing the last SDL window raises the close request twice, once as a window close and once as quit;
- winit surface alpha: a window created opaque is composited as if premultiplied-transparent;
- a clip applied inside a cached bitmap uses the wrong coordinate space, on GL and wgpu;
- colour adjustment on a cached bitmap in GL is applied to the cache and again when it is drawn;
- vector clips on GL fail when the host did not allocate a stencil buffer; fail with an `explain*`
  answer or allocate one, whichever the renderer contract says;
- the render proxy keeps a stale `kind` when a node's kind changes between frames (TypeScript `render`);
- atlas quads rasterise from the wrong source rectangle in the GL raster shape path;
- a zlib stream followed by trailing bytes: decide whether trailing data after a complete, valid stream
  is an error. Flight currently rejects it; state the rule in the function's documentation and test it.

Two of these, the render proxy kind and the SDL close request, were asked for on 2026-12-08. Say what
became of them.

## Not in this scope

Under discussion with the owner; do not start:

- behaviours the adapter wants that differ from Flight's by design: blend inheritance from the parent,
  additional blend factor sets, convolution alpha handling, gradient spread, smooth text sampling, and
  wrapping a render pass in cleanup. Whether any of these earns a seam in Flight is undecided.
- audio filters and effect sends;
- several windows served by one event pump;
- a GLSL front end for wgpu;
- anything about blend modes. `Subtract` is deliberately unnamed and the wgpu table already carries it;
  an earlier draft of this document listed it as a defect in error. Blend and composite questions are
  governed by [blend / composite architecture](blend-composite-architecture.md).
