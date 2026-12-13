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

## Held for the owner (not in this scope)

Audio filters and effect sends; one event pump serving several windows and libraries; a GLSL front end
on wgpu; text sampling and glyph rasterisation settings. Zero-patch cannot be reached without a ruling
on each; they are listed in status as the remaining blockers when everything above is done.

## Acceptance

- Each item above is closed in status with its outcome (fixed, present, seam named, or a real fork).
- Every new public function is reachable through the C surface so the stock Haxe bindings regenerate
  with it; no hand-written native glue is needed to call it.
- Normal gates for the touched packages and crates. No new gate, census or baseline.
