# Adapter zero-patch

Approved scope (2026-12-13). Goal: an adapter library builds against **stock Flight** — the published
crates, npm packages and the stock Haxe bindings — with no patched Flight source and no binary of its own.

The evidence is the patch list one adapter carries against the 0.7.0 release: 62 patches (44 native, 18
web). Tested against current sources: 1 is already in, 34 still apply, 27 no longer apply because Flight
has since rewritten the files. The list is a symptom report, never a source: read a patch to learn what
behaviour was missing, then build the answer in Flight's own architecture and names. Nothing in Flight
names the adapter, its framework, or a patch.

Every patch ends in exactly one of four places:

1. **Defect** — Flight is wrong for every caller. Fix it, with a test that fails without the fix.
2. **Capability** — a host or renderer feature Flight lacks. Add it on every backend that can support it
   (SDL and winit; GL and wgpu; Rust and TypeScript), reachable through the C surface.
3. **Seam** — behaviour that is the adapter's own emulation. Flight does not adopt the behaviour; it
   makes sure the adapter can get it from outside through a public, registered, tree-shakable seam.
   If a suitable seam already exists, the outcome is a sentence in status saying which one.
4. **Nothing** — superseded by a decision already taken.

## A. Defects (fix)

Still unfixed as of this writing unless marked "confirm":

- Deflate stream decoding (the wrapped form with a header and checksum trailer) rejects input with bytes after the trailer; accept a complete stream followed by
  more data (Rust and TypeScript).
- Line wrapping treats justified text like other alignments at the line end (Rust and TypeScript).
- Letter spacing: applied once when the shaper supports tracking, removed at line ends, and honoured by
  the canvas, DOM, GL and wgpu rich-text renderers and by group layout (Rust and TypeScript).
- Render proxy keeps a stale renderer when a node's `kind` changes without an adapter result.
- GL clip-contour drawing leaves the array-buffer binding changed.
- GL cached bitmap ignores colour adjustments when drawn.
- `ShapeCommandNumbers` is not exported from the shape crate's public surface.
- SDL quits on last-window close before the close-request veto runs.
- System font matching ignores style (weight, italic) when choosing a face.
- Gamepad service events are not delivered when the service is pumped separately from the window host.
- Cached-content clipping on GL and wgpu, native and web — confirm against the current clip code first.
- Render-pass cleanup after a failed GL node draw — confirm; most of it appears present.

## B. Capabilities (add, or confirm present)

Flight now has file drop, fullscreen state, window modes, system cursor, relative mouse, IME ranges,
touch metadata, pointer leave, GL context loss, surface alpha, window notifications, audio suspend, font
vertical metrics and font outlines. For each, confirm the adapter's need is met by the public API and
the C surface; a gap found is fixed here.

Not found in current sources, to add:

- Queueing generated PCM samples to a playing voice (pull or push), on the shared audio mixer.
- Reading back the presented frame on the winit host.
- Text-input rectangle and window controls (icon, cursor warp) where the two hosts differ — confirm.
- Holding the display awake / screen-timeout control without the caller owning a host subsystem handle.
- Reading the chosen graphics adapter's name, backend and type on the winit host, and preferring a
  hardware adapter when one exists.
- X11 window state notices (map, placement) on the winit host — only what the portable window API
  already promises; no X11 types in the public surface.

## C. Seams (the adapter keeps the behaviour; Flight keeps the door open)

- Blend inheritance from parent to child, and `alpha`/`erase`: the open blend registry on GL and wgpu.
- Gradient spread and scale-9 remapping of paths, strokes and gradients: the adapter rewrites its own
  shape commands before handing them over. Confirm nothing forces a patch to the rasteriser; the pixel
  snapping of a rasterised shape's origin is a Flight question — decide it on Flight's terms.
- Convolution alpha handling and custom shader inputs: `CustomShaderMaterial` and custom effects must
  accept named texture inputs and a blend state through public descriptors on GL and wgpu.
- Stencil availability for vector masks: a host option, not a changed default.

## D. Nothing

- Triangle fills and bounds: superseded by triangle lowering and `TriangleBatch`.
- Subtract and blend-factor patches: superseded by the blend registry.
- Build-profile tweaks: the adapter's own configuration.

## E. Custom shaders on wgpu (approved 2026-12-13)

A custom shader stays a key: the descriptor carries `shaderKey`, and each backend registers source for
that key in its own language. GL takes GLSL; wgpu takes WGSL. The wgpu renderer does not parse GLSL.

- Add the wgpu custom shader effect, registered with WGSL, at parity with the GL one (named texture
  inputs and uniforms included).
- Add a GLSL-to-WGSL translator as its own crate: a plain function from source text to source text,
  with no renderer dependency. It accepts modern GLSL; rewriting an older dialect is the caller's job.
  Confirm what the underlying parser accepts and state it in the crate's documentation.
- A direct path is welcome beside it: a register function that takes GLSL and registers the
  translated result. It lives with the translator, never in the wgpu renderer, so a wgpu user who
  never calls it carries no parser and gains no dependency.
- Rust only. A TypeScript twin would be a wasm package; record it as an open gap, do not build it.
- Drawing caller-owned 3D programs inside Flight's frame on wgpu is a separate question, not in scope.

## F. Embedding, event loop and windows (approved 2026-12-13)

Design for the hardest caller first: a foreign application (for example a .NET UI) that owns the
process, the message loop and the window, reaches Flight only through the C surface, and drives it.
Flight's own loop and windows are then one way of supplying the same things, built on top.

Layers, each usable alone:

1. **Portable event intake.** Functions that take Flight's plain input records (pointer, key, touch,
   text, resize, scale, focus) for a target and dispatch them. No native type crosses. This is the base.
2. **Rendering into a surface Flight did not create.** GL: a render state on a context the caller has
   made current. wgpu: a surface from a caller-supplied native window handle. Also an offscreen target
   whose texture or pixels the caller takes, for UI frameworks that composite themselves. Confirm which
   of these already work with no Flight window; build what does not.
3. **Caller-driven frames.** Update and render are calls the embedder makes, passing elapsed time.
   Nothing pumps, sleeps or owns `main`.
4. **Native event intake.** A convenience over layer 1 for a caller that shares Flight's SDL or winit:
   hand over one native event and a window. The backend's event type shows here and nowhere else.
5. **An event loop value.** Created once, windows are created from it, one explicit pump routes each
   event to its window and broadcasts application events. It carries its own signals (before and after
   pump, suspend, resume, quit). A window can return the loop it came from.
6. **The existing single call**, kept, composed from the above.

Rules:

- No process-global or thread-local loop, window or registry. A second library shares a loop by being
  handed it (or a window from it). An application that wants a global keeps its own.
- No hidden thread ownership. State the threading rule each value has; nothing assumes the thread that
  created the loop is the one that renders.
- Pump, then the caller renders each window. No per-window frame callback owned by the pump.
- Windows from one loop may share graphics resources (one wgpu device; a GL share group) as an option
  chosen when the later window is created. Independent is the default.
- Same shape on the SDL and winit hosts, and all of it on the C surface.

## G. Audio engines, routing and effects (approved 2026-12-13)

Two tiers, as rendering has. Design the seams expecting a user to bring a professional engine and for
that to be a full experience inside Flight, never a bypass.

**Shared tier — plain data every engine understands.** Audio resources, generated sample streams,
voices, buses (voices play into a bus, buses feed buses, ending at a master), an ordered effect chain on
a voice or bus, sends (a copy at a gain to another bus), a listener and positioned emitters updated by
an explicit call. Effects are descriptors with an open `kind`: filter (low-pass, high-pass, band-pass,
shelves, peak, notch), delay, reverb, compressor. Authoring-tool concepts (banks, events, snapshots,
authored parameters) are not in this tier.

**Engine tier — one package per engine, each a first-class peer.** An engine implements the whole
audio capability, including its own output device where it has one; the boundary is above mixing. Each
engine package exposes what it is good at in its own terms and gives a way down to its native objects
from Flight's handles. The application registers the engine it wants.

- The browser engine maps the shared tier onto the platform's audio graph.
- The built-in engine (the software mixer over the device crates) needs no C toolchain. It starts with
  gain, pan, filter and delay and may grow freely.
- A foreign engine as an opt-in backend the user links, never part of stock builds: build one against
  a freely obtainable positional-audio library as the proof that the two tiers hold, including its own
  environmental reverb and output selection in its own package. A commercial engine follows when the
  owner supplies its SDK; write the mapping of the shared tier onto its concepts now.

Rules:

- No silent degradation: an engine that lacks a shared effect reports it through an `explain*` query
  and leaves it out. The shared tier is a floor, not a ceiling.
- Flight's services flow into every engine: an explicit per-frame update, suspend and resume from
  lifecycle, and file loading through the loader.
- Check the bus and send mapping against the real engine APIs before the shared types settle.
- Package names are the builder's proposal in status; the owner confirms before they are published.

## H. Text sampling and glyph rasterisation (approved 2026-12-13)

Two independent controls, both on the text node, not on the text format: a format says what the text is
(weight, slant, size); the node says how it is turned into pixels and composed.

- **Sampling** of the rasterised text image: the same field bitmaps use, with its own default of
  smooth. It no longer inherits a renderer-wide smoothing setting.
- **Rasterisation**: antialiasing (none, greyscale), hinting (none, light, full) and fractional glyph
  positioning (on, off). These join the glyph rasteriser's inputs and the glyph cache key.
- **Raster scale**: explicit. The default follows the display scale; a fixed scale rasterises once and
  lets the transform stretch it.
- Defaults: smooth sampling, greyscale antialiasing, light hinting, fractional positioning on.
- A backend reports what it cannot honour through an `explain*` query (browser canvas text cannot
  reliably disable antialiasing or control hinting). Nothing is silently approximated.
- Coloured sub-pixel antialiasing is deferred.

## I. Caller-owned drawing on wgpu (approved 2026-12-13; sequenced after A to H)

GL already lets a caller draw its own programs inside Flight's frame through the render-state bracket.
wgpu gets the same in its own terms; nothing is flattened into a layer shared with GL.

- A wgpu bracket matching the GL one: the caller draws inside Flight's pass or into a texture, and
  Flight's state is intact afterwards.
- Handle-based functions on the C surface to create and destroy buffers, textures, samplers, shader
  modules, render pipelines (blend, depth, stencil, cull) and bind groups, and to set them and draw.
  Names and shapes follow the WebGPU standard; choose a first subset that can run an immediate-mode
  3D renderer, and say in status what was left out.
- Shader modules take WGSL; GLSL goes through the translator in section E.
- TypeScript needs only the bracket, since a browser caller already has the platform API.

## J. Codecs (approved 2026-12-14)

Flight stocks many codecs. Linking a third-party codec crate is allowed and does not change the terms
Flight's own source is offered under; what it changes is what someone shipping a binary must do. That
must be impossible to miss, so the packaging carries the distinction:

- **Default set — formats free to implement, decoded by dependencies that ask only for their notice.**
  These stay features of the default codec crates. Audio: add Opus and FLAC beside Vorbis, MP3 and WAV.
  Video: AV1, VP8 and VP9, with the WebM, Ogg and MP4 containers. Prefer pure-Rust decoders; a default
  build must not need a C toolchain. Where no suitable decoder exists, say so in status.
- **Platform decoders — a host capability, one crate per platform API.** Formats whose use is
  restricted (H.264, H.265, AAC) are decoded by the operating system's own decoder on Windows, macOS,
  iOS and Android. Flight ships no decoder for them. Linux has no single system decoder: offer an
  opt-in crate over what the user has installed, and report absence through the `explain*` query.
- **Anything that carries requirements beyond a notice is its own crate, named for the codec or
  library, never a feature of a default crate and never a default dependency of anything.** Adding it
  is a deliberate line in the user's manifest. Its documentation opens by saying, in one plain
  paragraph, that using it carries requirements of its own and where to read them. Use the form and
  the sites the license provenance policy already approves; if the policy has no site that fits, put
  that in status for the owner instead of inventing one.
- **A dependency check that fails the build when any crate in a default build falls outside an
  allowed list.** One check, fails on regressions only, no baseline to maintain.
- Selection, demuxing and decode stay behind the existing codec registries, so an unused codec is not
  linked. TypeScript keeps using the browser's decoders; a wasm decoder for a format the browser lacks
  is an open gap to record, not to build.

### Notices (decided 2026-12-16)

This closes the open notice-location question. Flight ships source and bundles nothing, so its own
record is an index; whoever ships a binary needs the texts themselves.

- **`NOTICE.md` at the repo root is the one site** where a linked dependency's terms are named. It
  follows the form the owner uses in his other libraries: one entry per third-party crate, its
  version, the name of its terms and where to read them. It has two parts: what a default build links,
  and each opt-in crate that carries requirements of its own, so the distinction above stays
  impossible to miss. Flight's own copyright stays in `LICENSE.md` only.
- **It is generated from the dependency graph, never hand-written**, by one script with a check mode
  that fails when the file and the lock file disagree. The provenance check treats `NOTICE.md` as it
  treats `LICENSE.md`, and nothing else changes in that check.
- **A command writes the full third-party texts for one exact build**: given a feature set and target,
  it collects each linked crate's notice text from the fetched sources into one file to ship beside
  the binary. The Haxe binding repo runs it when it builds binaries; an application developer can run
  the same command. Document it where the build is documented.
- The opt-in crates' opening paragraph points at `NOTICE.md`.

## K. Android (approved 2026-12-14; low priority, after everything else)

Android is an embedding case by nature: the operating system owns the process, the loop and the
surface. Section F's base layer is the Android contract; this section adds what feeds it. No new
architecture.

- Entry points, all supported: the app's own activity calling Flight through the C surface; the one
  the SDL host brings; and a premade one in the SDK through the winit host on the platform's native
  activity, with no Java of Flight's own. Build the winit one first.
- A surface built from the platform's native window handle. Surface loss on backgrounding is normal:
  the graphics device survives it and rebinds to the new surface.
- Lifecycle (pause, resume, low memory, back) is fed in by the entry point as events.
- A loader source for assets packaged inside the app.
- The soft keyboard goes through the text-input capability.
- Packaging an application is the builder of the app's concern, not Flight's.

## L. Audit of 2026-12-15: what the adapter's current patches still need

The adapter re-pinned and now carries 47 patches. Each was read against the base at `d1878d01d0`. About
21 still need work here. This section is that work, in the order to do it. It runs ahead of the rest of
J, and ahead of I and K.

Three earlier outcomes recorded as done were not in the code. Re-open them, and for every item below
record a test that fails before the change and passes after; for any "already present" outcome, a test
that proves it. A report without one does not close an item.

### L1. Defects

1. **Clip on a cached node.** The clip is applied with a transform that already includes the cache
   placement, so it lands offset whenever the cached bounds do not start at the padding. Fix in GL and
   wgpu, Rust and TypeScript (four places). Test with a non-zero cache origin under a translated, scaled
   parent. Previously recorded as already present.
2. **Colour adjustment on a cached node under GL.** The cache composite applies alpha only; wgpu applies
   the full colour scale and bias. Make GL match, in both languages. Previously recorded as already
   present.
3. **SDL host creation fails when stencil is requested from C.** Creation acquires the GL context with
   no options, which no longer matches a host that was given options. Pass the host's own options, and
   add a test that creates a stencil host.
4. **A resumed wgpu render pass loses stencil and scissor.** After a nested pass ends inside a clip, the
   outer pass resumes with stencil cleared and scissor reset. Rust and TypeScript.
5. **Compressed texture upload extents.** Mip levels smaller than a block are copied with their logical
   size instead of the block-rounded size. Rust and TypeScript.
6. **Text layout reads before the start of a zero-length group** when trimming line-end tracking (an
   empty bulleted paragraph). Rust and TypeScript.
7. **The wgpu scene walk has no cleanup after a failed node draw**, unlike GL.
8. **The binding generator drops the Haxe release function for paths** when the owned path moved to the
   shared carrier. The Haxe binding repo carries a one-file patch for it; absorb the behaviour so that
   repo carries none.

9. **Cached nodes on Canvas and DOM.** The fleet found the cached-clip offset may also affect these
   two renderers, and suspects cached alpha is applied twice somewhere. Prove each with a test; fix
   what is real, and record what is not.

### L2. Several windows on one loop (re-opens F)

The explicit loop and window owners exist only in the C layer; each window is still a whole host. On
SDL a second host is refused and the pump drains the whole queue, discarding other windows' events. On
winit each host creates its own event loop and discards it on drop. Deliver what F states: one loop,
several windows with per-window event routing and destruction, a loop that outlives any one window and
can be shared with another library, on both hosts, in Rust and through C. Proof is two windows on one
loop on each host, each receiving only its own events, one closed while the other keeps rendering.
Include a window decorations toggle.

### L3. Capabilities

In this order:

1. **Gamepad service:** events delivered in order (a press and release between two updates is not
   lost), hats, a stable native device identity, and rumble reachable from C. SDL controller remapping
   stays inside the SDL service.
2. **Compression:** decode a single member returning the bytes consumed and, on failure, a reason
   (incomplete, header, dictionary, data, checksum, output limit) through an `explain*` query; and
   reject over-subscribed or incomplete Huffman tables, more than 30 distance codes and a missing
   end-of-block code in every decode path. Rust and TypeScript.
3. **Shape rasterisation:** an option on raster shapes for a pixel-snapped origin and a caller-chosen
   raster scale, as text nodes now have, on GL and wgpu in both languages. Sizing policy stays with the
   caller.
4. **Keep the display awake with no window open**, on the SDL service host.
5. **A raw platform window handle** (the standard raw-window-handle values) lent from both hosts, for
   callers that must talk to the platform themselves.
6. **Mipmap generation for cube and array textures** on wgpu.
7. **Software mixer:** process the reverb and compressor effects it already describes, and give the
   delay damping and per-channel tap times; or open the processor set as a registry so a caller can add
   one. Prefer the registry if both are similar work.
8. **Small symmetry gaps:** pointer enter beside pointer leave; a window expose signal; replacing a lost
   GL context on the same window. Confirm an X11 minimise reaches the winit state subscription and fix
   it if not.

### L4. Rulings

- **Wrapped trailing whitespace:** add a general text layout option choosing between hanging (today's
  behaviour, the default) and preserving trailing whitespace at an automatic wrap. It is a layout
  option, not a text format field.
- **Tracking after an explicit trailing space** stays as it is.
- **Build optimisation levels** for development builds are the builder's to pass to cargo; no change
  here.
- **Performance:** take these where the change is a plain win with no behaviour change, each with a
  before-and-after measurement, at lowest priority within L: row-wise bitmap region read, write and
  fill; using the existing shaped-run cache on the layout path for short runs; encoding the
  presented-frame capture into the frame's own submission. Leave out upload de-duplication by comparing
  bytes and queued prefix command buffers unless a measurement shows a real cost.
- **Nothing here is copied from the adapter's patches.** Build each from Flight's own design; nothing in
  Flight names the adapter or its framework.

## M. Second audit of 2026-12-15: after the adapter re-pinned to a near-current base

The adapter now carries 39 patches against a base two commits old. Each was read against `eead66e557`.
Most are superseded and are the adapter's to delete. What remains for Flight is below. The closing rule
of section L applies: a test that fails before and passes after, or a test proving "already present".

### M1. Defects (ahead of the remaining L3 items)

1. **Convolution with preserve-alpha on wgpu** divides colour by the convolved alpha and re-multiplies by
   the source alpha; GL and the CPU path keep the convolved colour and restore the source alpha. Make
   wgpu match, Rust and TypeScript, with a readback test against GL and the CPU path.
2. **The Haxe binding generator drops guarded sections whose guard is not a host guard** (the SDL GL
   section), and types a native window return from a name pattern instead of the recorded abstract.
   Attribute sections from a declared guard-to-facade table and fail generation when a guarded section
   has no facade; derive abstract returns from the recorded signature. No name special-cases.
3. **`wrappedTrailingWhitespace` is unreachable from nodes.** Rich text and text label build their
   layout parameters with the option hard-coded off in every renderer. Add the field to rich text and
   text label data and pass it through every renderer, Rust and TypeScript.
4. **GL reset notification never arms on EGL under SDL**: the request is made but not honoured there.
   Make loss detection work on EGL, or report through an `explain*` query that it is unavailable.
5. **A tab inside a text group** is advanced to its tab stop by layout but drawn as one string by every
   renderer. Split or position at tabs on every backend.
6. **2D contexts without letter-spacing or font-kerning support:** layout subtracts tracking the measure
   never added, and kerning-off text is drawn kerned. Detect the missing property and keep layout and
   drawing consistent; add an `explain*` query. Do not add a per-character drawing fallback that breaks
   ligatures and combining marks without saying so.
7. **Finger events synthesised from the mouse** are delivered as touches on SDL; filter them, as
   touch-synthesised mouse events already are.
8. **The skipped-frame texture on winit** lacks the usage the surface has, so a backdrop copy fails on a
   skipped frame.
9. **Verify by running, then fix if real:** raw relative motion reported twice under an X11 confined
   pointer on winit; the GLSL translator's output for a uniform array of two-component vectors; whether
   the wgpu cache composite ignores a node's colour matrix.

10. **SDL turns the screen saver off when video starts**, so a display keep-awake hold has nothing to
    give back when it is released. Let the screen saver run by default unless the application already
    chose, so that a keep-awake hold is the only thing that stops it. Test hold and release.
11. **Window state on X11 under winit.** A caller subscribed to state, visibility and expose sees only
    "hide" when the window is minimised and only "show" when it is restored; the minimised and restored
    state changes do not arrive, and neither do hide on unmap nor show on map. An earlier test passed
    under one window manager. Reproduce with a real iconify, de-iconify, unmap and map sequence under
    more than one window manager and deliver each state change once.

12. **A copyable screen surface on winit without capture.** The only way to make the presented surface
    a copy source is to arm presented-frame capture, which copies every frame. A backdrop effect needs
    only the usage. Let a caller ask for a copyable screen target on its own; capture stays opt-in and
    is the only thing that copies per present.
13. **Changing an effect's parameters restarts it.** Setting a source's or bus's effects rebuilds the
    processors, so a parameter change drops the delay line or reverb tail already sounding. When the
    new chain has the same kinds in the same order, update the running processors in place and keep
    their state; rebuild only when the shape of the chain changes. Test a parameter sweep on a sounding
    delay for continuity.

14. **The screen saver default (item 10) breaks a windowless SDL video start on X11.** Setting the
    allow-screen-saver hint before video starts makes the service host's first clipboard read time out
    in a process whose windows belong to winit, and the selection is then owned empty. Start video
    first and enable the screen saver afterwards, only for the first video owner and only when neither
    the application nor the environment chose. Test the clipboard read on a service host beside a winit
    window.
15. **X11 window state under winit (item 11), remaining differences.** A transient reparent by the
    window manager reports hide and show, three times over; it should report neither. When a window is
    mapped or restored, expose arrives before show; report show first. An unmap that is not an iconify
    stays "hide" only: treating it as minimise is the caller's reading.
16. **The Haxe generator names a generic ownership type after its last type argument**, so the GL scene
    render proxies are typed as the GL render state while the prepare call takes a bare host pointer,
    and callers cast. Only a non-generic ownership type names a carrier; give the proxies their own
    carrier and type the prepare parameter with it.

### M2. Capabilities (merge with the matching L3 item where one is open)

1. **Convolution kernels up to 15 by 15** on GL and wgpu, Rust and TypeScript; GL at high precision. The
   large-kernel path on wgpu is a separately registered runner so a small-kernel user pays nothing, and
   it must not overwrite an earlier pass's weights before submit.
2. **Audio:** per-source auxiliary sends with gain; a way to reach the SDL service mixer's effect
   processor registry from Rust and C; built-in reverb and compressor processors; a delay with damping
   and per-channel tap times. Extends L3.7.
3. **Gamepad, on the SDL service:** the host's instance id; a model identity when there is no serial;
   axis, button and hat counts on connect; the extension buttons and paddles; a remap notification; and,
   opt-in, the raw joystick view of a mapped gamepad. Extends L3.1. The service still never drains the
   process-wide queue.
4. **Shell:** a spawn that reports a launch refusal, with the reason, at the call.
5. **Compression:** on a failed member decode, also return the bytes decoded so far and the bytes
   consumed. Extends L3.2. The six failure reasons stay as they are.
6. **Shape rasterisation:** a raster scale mode that follows the node's on-screen scale per axis, capped
   at the device's maximum texture size, with grow-only backing. Extends L3.3. No caller-supplied
   resolver closure.
7. **A public way to rasterise rich text to a native canvas surface** if the canvas renderer's existing
   entry point does not already serve a caller that owns the surface; record which.

8. **Window state queries.** The window capabilities can set and subscribe but not read: there is no
   query for whether a window is focused, whether it is fullscreen, its minimised or maximised state,
   or which screen holds it. A caller tracking these from subscriptions cannot know the state before
   the first event. Add the reads beside the existing setters and subscriptions, on SDL and winit, in
   Rust, TypeScript where the host exists, and C.

Left with the adapter: legacy touch numbering and the synthesised mouse stream; clamped positions while
the pointer is locked; fine-grained decompression message names; enabling build features of
dependencies; upload de-duplication and queued prefix command buffers.

## N. Caller drawing on both backends, and host holes (approved 2026-12-16)

The adapter's remaining patches are nearly gone; what still forces it to ship a binary is native code it
compiles beside Flight. Two parts of that are Flight's to close. Code that reproduces another
framework's exact numerics is not, and is not in this section.

### N0. The caller-drawing API is Rust first, in every language

Today the bracket (begin and end a caller draw) exists in Rust, TypeScript and C on both backends, but
the objects a caller draws with exist only as C glue in the FFI crate, and only for wgpu. Rust and
TypeScript callers are handed the native context and make raw calls. That contradicts both the reason
Flight owns this API and the rule that Rust is the API and C is generated from it.

- The objects and calls of N1 and N2 are public Rust in `flight-render-wgpu` and `flight-render-gl`.
  Move the existing wgpu resource builders out of the FFI glue into the render crate; the C and Haxe
  surface is then generated from the Rust like everything else, and the hand-written glue goes.
- TypeScript has the same API in `render-wgpu` and `render-gl`, on WebGPU and WebGL 2, at parity.
- The native context stays reachable inside the bracket in Rust and TypeScript as the explicit escape;
  a caller who stays on Flight's objects never needs it.

### N1. A GL twin of the C caller-drawing surface

On wgpu a C caller can create buffers, textures, samplers, shaders and pipelines and draw with them
inside Flight's frame. On GL there is only a scoped callback with a live context, so a caller must make
raw GL calls. Flight owns an API here on purpose: a raw call can crash or corrupt the frame, and a
caller should never have to guess what state Flight's renderer leaves or expects.

- Add the same set of objects and calls on GL, in `flight-render-gl`, with their own GL-named functions:
  buffers, textures and views, samplers, shader programs, pipelines, bind points, draws, scissor. Each
  backend keeps its own crate and names; they offer the same objects, not one generic layer.
- Flight saves and restores its own GL state around a caller draw. Inside a draw the caller needs no
  raw GL call for anything this surface covers.
- Rust and TypeScript first (N0), then C and Haxe through the generator, with the same lifetime and
  token rules as wgpu.
- Proof: one scene drawn through each backend's surface from strict C, matching pixels within the
  parity tolerance, with Flight content drawn before and after it unharmed.

### N2. The state both surfaces must express

Each item on wgpu and on GL, in Rust, TypeScript, C and Haxe:

- blending by any source and destination factor pair, separately for colour and alpha, and the blend
  operation (add, subtract, reverse subtract, min, max);
- stencil compare, the three stencil operations per face, read and write masks, and a reference value
  the caller owns. Say how a caller's stencil use coexists with Flight's clip stencil; if it cannot
  share the attachment, the caller's own target (below) is where it applies;
- a colour write mask;
- depth compare and write, culling and front face, as now;
- block-compressed texture formats the device reports, with an `explain*` query when one is missing;
- sampler address mode per axis, anisotropy, and LOD bias;
- drawing into a texture the caller created, with its own depth, stencil and sample count, cleared
  with caller values, and then sampled by the caller or composited under or over Flight's content;
- reading a caller texture back to bytes, and copying texture to texture;
- vertex formats: add normalised and plain 8-bit and 16-bit forms beside the current set.

### N3. One shader source

- The GL surface takes GLSL. The wgpu surface takes WGSL.
- Make the existing GLSL-to-WGSL translator reachable from C and Haxe, behind its feature, with its
  refusals reported through an `explain*` query, so a caller can keep GLSL as its one source.
- No compiler-internal module form and no binary module form is accepted.

### N4. Host holes

A C function exists, or should, and no desktop host fills it. On SDL and winit unless stated:

- window opacity;
- user and application folders (`HostAppPathCapability`);
- screen refresh rate on winit, and a closest-display-mode query;
- title and starting location on open, save and directory dialogs;
- a message dialog on winit;
- a C and Haxe call to request pointer lock (the capability exists in Rust);
- C and Haxe registration of an audio effect processor on a mixer;
- writing to a child process's input must not raise a broken-pipe signal;
- every preferred locale, not only the first;
- a way to force a GL context loss in tests.

## O. Capabilities that exist only in the C layer (approved 2026-12-16)

Rust is the API; C is generated from it or lowers it thinly; TypeScript keeps parity. An audit of the
hand-written files in `crates/flight-ffi` found about a hundred C functions holding capability that a
Rust or TypeScript caller cannot reach. Each becomes public Rust in the crate that owns the domain,
the C function then calls it, and TypeScript gains it where a web equivalent exists. N0 already covers
the custom-draw objects, recorder and texture descriptor.

In this order:

1. **Rendering with wgpu into a window the caller owns.** Device and adapter selection, surface
   creation from raw window handles, alpha mode, suspend and rebind on surface loss, resize, and device
   loss polling live only in `caller_wgpu_glue.rs`. Make it a host crate named for the capability, with
   the same behaviour, so a Rust embedder calls Flight instead of rebuilding it. This is the embedding
   case: a foreign application owns the window and Flight renders into it.
2. **GL context bring-up and ordered teardown.** Turning a current GL context into a ready Flight
   drawing context, and releasing everything built on it newest first, is assembled in the C layer for
   both the caller-context and SDL paths. Public Rust in `flight-render-gl` or the GL host crate; the
   example that does it by hand then uses it.
3. **One loop and window model across SDL and winit.** Each backend has a shared loop in Rust; only C
   has the model over both: pump every open window, report exit when all have closed, request exit,
   ask whether a window is open, and refuse a destroy during dispatch or with live children. Public
   Rust, with C calling it. Include asking a single window to exit.
4. **The SDL run loop is written twice.** The C run function pumps, calls the frame callback and
   sleeps on its own. It calls the Rust run loop instead.
5. **Small items:** a cached screen render target per window destroyed with the window, and confirm
   both C paths create it with the same options; default-framebuffer readback on GL; applying a
   registered GL effect by kind; choosing the first supported compressed format; replacing a morph
   shape's primary morph and saving and restoring its bindings (Rust and TypeScript); tweening node
   properties by name in Rust, as TypeScript already does.
6. **The reverse, Rust-only and unreachable from C:** rumble on the window host; audio capture and
   device status on the SDL service; the SDL service failure explanation. Expose them.
7. **The generator file itself** defines several hundred C functions directly. Read it for the same
   pattern and list what it finds in status before changing anything.
8. **A ratchet so this does not recur.** Propose in status how to detect mechanically a hand-written C
   function that holds behaviour with no public Rust counterpart (the host sections already fail the
   build on drift against their crate's public functions; extend that idea). Build it only if it can
   fail on regressions without a baseline to maintain.

Defaults applied only at the C boundary (a default window size, a default title) move to the Rust
constructors, so both languages get the same defaults.

## P. API shape for managed callers, effects chains and bitmap defects (approved 2026-12-17)

The adapter has begun replacing its native code with Haxe over Flight's C functions. Its measurements
show a managed caller coordinating Flight's bulk work is as fast as native code, and that what stops
the rest is the shape of the API, not speed. Each item is stated in general terms; none is specific to
the adapter's framework.

### P1. Defects

1. **A shape fill the mesh path cannot express draws nothing, silently**, when no rasteriser is
   registered. Add the `explain*` query for that miss, and a guard-layer warning.
2. **The wgpu custom shader effect allocates a uniform buffer and bind group on every draw.** Use the
   uniform ring the other wgpu effect passes use.
3. **Bitmap CPU operations ignore the bitmap's declared pixel format**: pixel reads and writes, region
   copies, filters and copies index the data as one byte order whatever `format` says. Honour the
   format in every CPU operation, or refuse with an explanation; do not read it wrong.
4. **Bitmap transforms map the pixel index, not the pixel centre**, so a 2x nearest upscale changes
   source column one destination pixel early; and Rust and TypeScript round a tie at minus one half
   differently. Map pixel centres and make the two languages agree. Test the 2x nearest case.
5. **X11 window state under winit, third pass.** With no window manager, the adapter's probe still
   differs on unmap, map and reparent. Reproduce without a window manager as well as with two. An
   unmap that is not an iconify still reports hide only.

### P2. Bindings a managed caller can use (the generator, in this repo)

1. **Typed Haxe facades identical on HashLink and hxcpp** for every function, including the
   caller-drawing objects, render pass and custom draw brackets and commands, and shape command
   tokens, which today exist only as raw externs whose parameter types differ per target. One source
   must compile for both. On hxcpp the raw externs must be callable as generated: typed pointers, not
   untyped ones the C++ compiler will not convert, and a handle type that can live in arrays, maps and
   objects.
2. **HashLink/C export names.** Export prims under the names HashLink's own C output calls, beside the
   lookup table, so an application compiled through HashLink/C links against the stock library with no
   symbol renaming.
3. **Callbacks a managed caller cannot pass.** Bridge the text measure function to native Haxe the way
   the mixer processors are bridged, and apply the same treatment to every remaining callback-taking
   function in the generated surface; list in status any that cannot be bridged. Where a result is a
   one-shot answer (the file and directory dialogs), also offer a request-and-poll form.

### P3. Bulk and value forms

1. **A scale-9 mapper built from values** (grid rectangle, target bounds, axis scales, the standard
   nine-slice rule) beside the callback form. Rust, TypeScript and C.
2. **A whole shape command list read and written as one flat buffer** (tags plus a packed number
   area) beside the per-token calls. Rust, TypeScript and C.
3. **Recording many custom draws in one call**, validated once per batch where the bound state does
   not change: per draw, the index range, base vertex, first instance and dynamic offsets.
4. **Per-glyph access on a shaped run**: read and write the advances and offsets of glyph *i*.
5. **Small reads:** a texture's source size from C; wgpu device limits and downlevel flags a caller
   needs to choose a path, without building a throwaway pipeline; preferred locales and user folders
   with no window open; a window-creation failure as a stage and a platform message in separate
   fields, on SDL and winit; pointer-lock state readable immediately after a request, as pending.

### P4. Effect chains

On GL and wgpu, for custom shader effects, in Rust, TypeScript and C:

1. An effect input that names the chain's original source, and optionally a named earlier step's
   output.
2. An optional blend preset per effect pass.
3. Filter and address mode per input.
4. **An explicit bake-and-cache function, not a node property.** A named function the caller invokes
   that renders a node into a padded target, runs an effect chain over it, and returns a cache the
   caller owns, holds, redraws in place of the node, and invalidates. It does not attach a filter list
   to a node and nothing is applied on the next frame without a call. See
   [anti-goals](anti-goals.md): the auto-applying filter property stays out.

### P5. Recorded, not started

- Immediate per-draw data for custom draws: the reported cost was measured on a software GPU only.
  Revisit with a hardware measurement.
- A CPU vector rasteriser that runs on every target including a document-less JavaScript runtime.

## Q. One complete feature bundle for the C library (approved 2026-12-17)

Every host capability of `flight-ffi` is an opt-in Cargo feature and none is on by default, which is
right. But the `native` bundle is incomplete: it omits the winit host, the GLSL-to-WGSL translator,
rendering into a caller-owned window, and the platform decoders. A binding library therefore composes
its own list, misses capabilities that exist, and its consumers rewrite that list.

1. **`native` means everything that builds on the target platform and adds no run-time package
   requirement.** It includes both window hosts, the translator, caller-owned-window rendering, the
   canvas hosts, shell, net, text, IPC, the pure-Rust codecs and the video hosts, and on each platform
   the decoder that ships with the operating system (Media Foundation, the Apple toolboxes, MediaCodec).
   Platform-specific features resolve per target inside the bundle, so one name is correct everywhere.
2. **Kept outside the bundle:** anything that requires a package at run time on a default system
   (today the OpenAL engine and the GStreamer decoders), and test-only features. List these in the
   manifest comment with the reason.
3. **Any Cargo feature of a dependency that a C caller needs** (shader source languages on wgpu, for
   example) is turned on by the Flight feature that needs it, not left for the consumer to pass on the
   command line.
4. **Proof:** CI builds `flight-ffi` with `native` on each hosted operating system and the strict C
   proofs compile against that header. A new host feature that is not in the bundle or in the excluded
   list fails a check.

## R. Third audit: defects, bitmap regions, effect chain targets (approved 2026-12-19)

From the adapter's results on a recent base. Sections N to Q are landed; this is the next batch.

### R1. Defects

1. **Writing a block-compressed mip level smaller than one block is refused** on wgpu: a region reaching
   the level's edge must be written at its physical, whole-block size. Test levels of 2x2 and 1x1.
2. **The winit host configures a surface with an alpha mode the surface does not support.** Fall back to
   a supported mode, and make the choice readable.
3. **Window focus on winit under X11** is dropped when requested in the same turn the window is shown,
   and does nothing without an EWMH window manager. Hold a request until the window maps; activate
   through the window manager when it advertises support, otherwise raise the window and set input
   focus directly. Test with no window manager and with two.
4. **Hidden and minimized are two facts on X11, reported independently.** An unmap reports hide. It
   also reports minimize only when the window manager has marked the window iconified; a map reports
   the mirror. Never infer one from the other, and report the same sequence for the first transition
   as for later identical ones (today the first unmap reports hide and a later one hide then
   minimize). With no window manager an unmap is hide only.
5. **The Haxe generator types the SDL service user-folder kind as the gamepad event kind** in the
   top-level facade. Fix the cause (how an enum parameter is resolved), not the one function.
6. **A wrong handle crashes.** Passing a render state where the device reads take the host's device
   carrier crashed a managed caller. Every handle-taking C function refuses a handle of the wrong kind
   with an explanation; check the generated lowering for the others of this shape.
7. **Desktop hosts do not request optional device features Flight's own API gates on.** Neither host
   requests immediate data, so it is unusable; the SDL host requests no texture compression features
   while winit does. Each wgpu host requests, when the adapter offers them, every optional feature
   that a public Flight function is gated on, from one shared list.
8. **A canvas uploaded as a GL texture can miss draws issued just before it** in Chromium under load.
   Reproduce; then add an explicit, opt-in commit-before-upload option on the web GL upload path (a
   one-pixel read is the reported remedy and has a cost, so it is not the default), with the cost
   stated in the option's documentation.
9. **Verify the text measure callback is reachable from native Haxe** on HashLink and hxcpp with a test
   that installs one and sees it called during layout. The adapter reports it is not; the bridging
   work reported every callback covered.
10. **SDL pointer lock** settles only at the next pump. Apply it synchronously on the creator thread
    where SDL allows, or make the applied state readable immediately after the request.

### R2. Bitmap

1. Width, height and histogram bins readable from C and Haxe.
2. Copy a region into a region converting premultiplied to straight alpha, straight to premultiplied,
   or forcing opaque, in one call.
3. Premultiplied source-over of a region, with an opaque-destination flag, beside the straight-alpha
   rule the region composite already has.
4. A bulk alpha-mask combine of two regions.

Rust, TypeScript and C, with the out-aliasing tests the testing rules require.

### R3. Effect chains

1. The chain driver can write its result into a caller's target.
2. A named step can be read in place, without a copy.
3. An orientation flag on bitmap inputs.
4. The full blend preset list on GL custom effect passes, matching wgpu.
5. The wgpu custom shader effect accepts GLSL through the translator, with its uniform layout
   reflected from the source, so one effect source serves both backends.

### R4. Text

A public function that lays out and draws one rich-text node into caller-owned pixels without a scene
render pass, on the native canvas host. State what it shares with scene rendering so the two cannot
drift.

### R5. Report first

What the nine-slice mapper does with fills. It maps geometry; say in status whether gradient, bitmap
and textured-triangle paint is adjusted so it lands correctly in the stretched slices, on each
backend, with a picture or pixel samples. Do not change it; the owner decides whether paint mapping is
part of the feature.

## T. Fourth audit: SDL host defects and desktop window capabilities (approved 2026-12-21)

### T1. Defects

1. **A gamepad removed before its addition is read ends the application.** The SDL window host and the
   gamepad service open the device named by an added event; when the device has already gone the open
   fails, the failure is returned from the whole pump, and the caller's loop exits. Pass over an
   addition SDL no longer lists (its removal follows in the same queue), on both the window host and
   the service. Separately, any pump failure records its reason where the host's failure explanation
   reads it. Test with a virtual device attached and detached between two pumps.
2. **Background and foreground are read late.** SDL sends the will-enter-background and
   did-enter-background events for handling as they are sent, not when the queue is next read; on
   mobile the process may be suspended before the next pump. Take them in an event watch so the host's
   lifecycle state reads background from the moment either is sent; listeners still hear the change at
   the pump. Test an event sent after a pump and before the frame is drawn.
3. **Check and report:** after a maximized window is restored under winit on X11, is an expose
   reported? If not, fix it. The rule of R1.4 stands: with no window manager an unmap is hide only.

### T2. Transparent windows

A `transparent` window option on the SDL host and the winit host, readable back as supported or not.
On X11 a transparent window must not ask the compositor to step aside, and that setting must not leak
to windows made afterwards. A GL window needs an alpha channel in its context. Rust and C.

### T3. Desktop window capabilities

Each as a host capability with a support query and an `explain*` for the unsupported case, on both
desktop hosts where the platform allows, in Rust and C:

1. Display scale on window metrics.
2. Interactive move, and interactive resize from an edge or corner, handed to the window manager while
   a button is down.
3. A cursor from caller pixels and a hot spot; and the missing not-allowed system cursor.
4. System theme, light or dark, with a change notification.
5. Stacking: place a window just above or below another, or at the back, without activating it.
6. Keyboard grab, and pointer confinement to a rectangle.
7. The native window and display handles and their kind, from one query.
8. Fullscreen state readable immediately after a change.

Not taken: a toolkit-specific theme variant hint, and minimize-on-focus-loss.

Nothing here patches a third-party library's source or edits the lock file to substitute one.

## U. Fifth audit: bindings by structure, nine-slice defects, drop events (approved 2026-12-22)

### U1. Language bindings follow the C lowering by structure, not by name

The Haxe binding generator re-derives each C signature from the Rust signature with its own generic
rule, then corrects the disagreements from hand-kept lists of function names: 32 reviewed skips, 28 of
them the single fact "the C layer lowered this slice to one list handle", plus a retained-callback
list and a table of scalar out-pointer types. A new function of an already-known shape therefore
passes here and fails in the downstream generator. This has happened three times in a week.

1. The C generator publishes what it emitted: for every exported function, its C parameters and
   return, and for each the lowering used (pointer and length, list handle, pool handle, owned
   return, retained callback, typed scalar out-pointer, and so on). One machine-readable description,
   written by the generator that made the decision.
2. Every binding generator emits from that description. No binding generator infers a C signature
   from a Rust one.
3. The name lists go. An entry survives only where it records a policy choice that cannot be derived
   from structure, and its reason says so.
4. A check in this repository runs the Haxe generation over the whole C surface with every host
   feature enabled, for both Haxe targets, and fails on a refusal. It runs on every change to the C
   surface.

### U2. Nine-slice paint defects

Reproduce each against the shape crate alone before fixing.

1. **Line state is lost across the split.** After the first end-stroke, the mapped stream re-emits
   only the last line paint command, so a line style followed by a line texture or gradient style
   loses its thickness and draws nothing. Re-emit the whole line state before each region's pieces.
2. **Triangle geometry in a fill group is dropped.** A texture fill followed by draw-triangles maps to
   a bare move and end-fill. Triangles carry their paint in their texture coordinates: leave them to
   the registered vertex rule, unsplit. Check a draw-path command carrying its optional winding
   argument for the same loss.
3. **The explanation reports complete when geometry was dropped.** It reports any geometry the split
   cannot carry, by command key, and is never complete in that case.
4. **Cost.** A 56-command shape maps in about 4 microseconds geometry-only and about 150 with paint.
   Profile the split; the flattening tolerance and the per-region contour clipping over every contour
   are the suspects. Regions a contour does not touch are skipped without clipping. Report before and
   after in status; the aim is the same order of magnitude as a hand-written remap of the same shape
   (about 55 microseconds).

### U3. Web pointer positions stay whole

Surface-local pointer positions divide before multiplying, so a whole-pixel position on an unscaled
canvas arrives as 110.00000000000001. Multiply first. Test whole positions at pixel ratios 1, 1.25,
1.5 and 2.

### U4. Drop events with their parts

The input drop capability reports files only. Report a drop as its parts in the order the platform
sends them: begin, each file, each text, complete, grouped per drop; a drop that names no window
reaches every window. SDL host in full; the winit host reports the file parts it can and says through
its support query that text is unavailable.

### U5. Check and report: rich text into caller pixels from C under the winit host

R4 delivered rich text drawn into caller pixels. Confirm from a strict C consumer built with only the
winit host feature that layout and drawing are both reachable with no private function made public,
and that the CPU rasteriser it needs is linked by that feature. Fix what is missing.

Recorded, not approved: drag and drop with actions (enter, over, leave, drop with a chosen action,
data by type, drag out). Neither windowing library provides it, so it means speaking the platform
protocol directly; it needs an owner decision.

## V. Sixth audit: windows without a renderer, a waiting pump, winit window handles (approved 2026-12-23)

All three apply to both desktop hosts, in Rust and from C, with a strict C proof each.

### V1. A window Flight does not draw to

A host window that Flight shows, sizes and delivers input for, with no GL context and no WGPU
presentation surface, so the application can draw to it through its own graphics API. Some drivers
refuse a second presenter on one window, so "create it and ignore it" is not a substitute.

- One shape on both hosts: the host options' render backend gains a "none" choice. Not a backend enum
  on one host and a boolean on the other.
- Every other window capability stays: input, size, display scale, cursor, fullscreen, platform
  handles.
- Flight's renderers and presentation are unavailable on such a window. That is a support query
  answering plainly, and a guard warning on an attempt to present; never a panic and never a silent
  no-op.
- The winit host keeps no device for such a window unless asked; a device for offscreen work is a
  separate, explicit request.

### V2. A pump that waits, and a wake from any thread

The pumps never block, so a consumer that drives its own frames can only sleep in short slices and
poll, which measured hundreds of wake-ups a second while idle.

- A pump that waits up to a timeout for the first event when none is queued, then queues what came
  exactly as the non-blocking pump does. Zero timeout is the existing pump.
- A wake handle, creatable from the host and usable from any thread, that ends the wait early. Waking
  with no wait in progress makes the next wait return at once, once.
- The wake is a plain value with explicit teardown; it reports false once its loop is gone.
- Both hosts. The SDL host provides it too, so no consumer calls the windowing library directly for
  it.
- Proof: an idle loop at one frame a second wakes a handful of times a second, not hundreds; input
  and a cross-thread wake each end the wait within a frame.

### V3. Platform handles for a winit host's window

The SDL host lends its native window, which the existing descriptor call turns into display and
window handles. The winit host has no equivalent. Add it, returning the same descriptor, so one C
path serves both hosts. Confirm the SDL GL host route is reachable from C as well and fix it if not.

## W. Windows sharing GL objects, and one wait for every window (approved 2026-12-27)

Two host capabilities the adapter still supplies itself after the 0.8.0 pin.

**W1. Explicit GL context sharing.** Two windows of one application must be able to draw each other's textures and buffers. Sharing is stated, never implied by whichever context happens to be current: the SDL host's creation options name the existing host whose GL objects the new one shares, absent by default. A support query reports whether sharing took effect, and when the driver refuses, creation still succeeds unshared and the query says so; nothing is printed. Reach it from C. Proof: a texture created through one host is drawn by a second host that named it, read back and compared; where sharing is refused the test reports unsupported instead of failing. Say in status whether the winit host has an equivalent case or none.

**W2. A wait that covers every window.** An application with several windows needs to sleep until any of them has something to do. Add a wait on the shared native loop: it blocks until an event is pending for any host on that loop, the timeout passes, or the existing wake handle is signalled, and it dispatches nothing itself, so the pumps that follow deliver the events in order. Both hosts, reachable from C. Proof: two windows, an event injected for the second wakes a wait started with a long timeout; a wake from another thread does the same; an elapsed timeout returns with nothing pending.

## Order

A to U are closed except P5's two open questions and the U follow-ups in status. V: V3, then V2, then
V1.

## Acceptance

- Each item above is closed in status with its outcome (fixed, present, seam named, or a real fork).
- Every new public function is reachable through the C surface so the stock Haxe bindings regenerate
  with it; no hand-written native glue is needed to call it.
- Normal gates for the touched packages and crates. No new gate, census or baseline.
