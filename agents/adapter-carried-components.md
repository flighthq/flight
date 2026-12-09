# Components an adapter had to carry (2026-12-07)

Scope for new Flight crates and packages, and for extensions to existing ones, found by reviewing what the OpenFL adapter (`github.com/openfl/openfl-flight`, head `5609528`) carries beside Flight. The adapter is evidence of what a real consumer could not get from the SDK. It is not the specification: each item below is designed as a Flight component in Flight's own terms, for any consumer.

Runs beside [FFI usability pass 9](ffi-usability/pass-9.md), which stands. The native census residual is 17 rows on base `3997ceb3c`; builders move here as their census lanes finish.

## Rules for every item

- **Rust is the source of truth and TypeScript is at parity.** Each item lands in both, with colocated tests, through the usual checkpoints.
- **The C surface follows.** Every new public value is generated and reachable from C or carries a by-design reason, under the pass 8 ratchet. Nothing here adds a residual row.
- **Nothing is copied from the adapter or from any library it drew on.** Build from the published format or protocol and Flight's own architecture. The adapter's code and patches may be read as bug reports and as a description of the behaviour wanted. See License Provenance in `AGENTS.md`.
- **The line between Flight and an adapter:** Flight owns formats, capabilities and rendering seams. An adapter owns the emulation of another framework's API. Where an item below says something stays out, that is why.
- Process is pass 5 and pass 8: small landings, narrow checks, one review, heavier review only for pointers, lifetimes and threads across the C boundary.

## Build

### 1. Canvas on native, and the canvas renderers from Rust

Amended 2026-12-07 by the owner. This replaces the earlier minimal slice and withdraws "no software scene renderer".

`flight-surface` declares `CanvasSurface` and `HostCanvasCapability`, and `flight-host` declares the canvas context. The canvas context is an API contract for rendering. A name that exists in both languages holds the same contents in both; a partial crate under a shared name is a broken promise.

- **Complete the contract.** `Canvas2DContext` grows to everything the TypeScript `scene2d-canvas`, `effects-canvas` and `textshaper-canvas` packages use: image drawing, composite operations, linear and radial gradients, patterns, pixel read and write, image smoothing, and whatever else those packages call.
- **`flight-host-canvas` implements all of it** on native, on the same terms as `flight-host-text` and `flight-host-image-codecs`. The rasterising library behind it is an implementation detail and stays out of every public name. Text drawing uses the registered `flight-host-text` fonts and outlines. Upload to GL and wgpu textures goes through the existing live-image and external-image seams.
- **`flight-scene2d-canvas` is the canvas scene renderer in full,** and becomes the source for the TypeScript package. The shape path is its first landing, not its contents. No crate, module or public name is created for a rasteriser on its own.
- **`flight-effects-canvas` and `flight-textshaper-canvas` follow,** each a full port under the same name as its TypeScript package.
- **Emit quality is checked once, early.** After the first landing, integration compares the emitted TypeScript for the shape path with the hand-written file it replaces and records the result in status. Emitted code that reads worse is a compiler defect to fix; the port continues.
- An FFI feature `host-canvas`, added to `native`. A strict-C program renders a rich-text node and a gradient-filled shape on GL and wgpu, and a scene through the canvas renderer, and reads back known pixels.

### 2. Custom drawing inside a Flight frame

A caller can already register its own kind with its own renderer. What it cannot do safely is issue its own GPU calls inside `submit`: it must flush Flight's batches and repair Flight's state by hand.

- **No new node kind.** The caller defines its kind on the fly, as today.
- **A bracket pair per backend,** named by the `begin*` / `end*` rule. GL: begin flushes pending batches and lends the context; end invalidates Flight's cached state so the next draw rebinds. wgpu: begin flushes and lends the live render pass; end takes it back. State the lending rules in the header as for the existing pass brackets.
- **A custom renderer that C can supply.** `NodeRenderer` holds plain function pointers with no context, which pass 4 set aside. Add a renderer form carrying a user-data pointer and a release callback, on the existing callback contract, so a C caller can register a renderer for its own kind and use the bracket inside it. Independent review for this one.
- Tests: a custom kind drawn between two built-in nodes on GL and wgpu, in Rust, TypeScript and strict C, with the built-in nodes unaffected before and after.

### 3. Sockets

`flight-socket` covers WebSocket and a raw TCP client.

- Add UDP datagram sockets, TLS over TCP, a listening TCP server with accepted connections, and host-name resolution, each as a capability the host supplies. `flight-host-net` supplies them on native. On the web they are absent capabilities, reported through the usual `explain*` path, not stubs.
- Keep the existing shapes: options as plain data, connection handles owned by the backend, signals for incoming data and close.

### 4. HTTP cookies

`flight-net` has no cookie handling on native.

- A cookie store: parse and serialise `Set-Cookie` and `Cookie`, match by domain, path, secure and expiry, with an explicit jar value the caller passes to a request. No ambient global jar.
- Decide in status whether it is part of `flight-net` or its own package by the bundle rule: a caller who never uses cookies pays nothing.
- Domain matching against registrable domains needs the public suffix data. Do not commit that data. Take it as caller-supplied input with a documented fetch recipe.

### 5. Streaming audio

`flight-audio` plays decoded clips. There is no way to feed generated samples.

- A sample-stream source: the caller queues interleaved PCM and reads back position and pending length; the stream mixes with clips on the same device and obeys the same volume and pan path. `flight-host-sdl` supplies it on native, the web host through its audio worklet path.

### 6. AMF codec

A new codec package, alongside `abc` and `swf`: read and write AMF0 and AMF3 to and from plain data values. No class-alias registry and no object model of another framework; unknown typed objects surface as plain data with their type name.

### 7. ATF textures

Add the ATF container to `texture-formats`, decoding to the same texture descriptors the other containers produce.

### 8. Printing

A new package: a print job built from explicit pages, each a rendered image or a scene the caller renders, sent through a host capability. Web host first. On native hosts it is an absent capability until a host supplies one; say so through `explain*`.

### 9. Small host gaps

- Preferred locale on the SDL and winit hosts, feeding `flight-intl` and `flight-app`.
- Gamepad input on the winit host, which today has an inert attachment.
- System cursor, fullscreen state reported from the native window, and surface alpha mode, on both native hosts.
- `open_shell_external_url` supplied by the windowed native hosts.

### 10. Behaviour fixes

Each is small, lands on both the TypeScript and Rust sides, and comes with a test that fails before it.

- Text layout wraps a word wider than the line at glyph boundaries and keeps source indices.
- Bitmap caches allocate stencil storage and clip in the cached node's coordinates, on GL and wgpu.
- A nine-sliced shape keeps separate coordinate data for each path command.
- A custom shader effect binds its named bitmap inputs.
- Subtract blending on wgpu is destination minus source, as on GL.
- Native shape commands keep fractional coordinates.
- A stat on a missing path reports absence, not epoch metadata.

Not included: inheriting a parent's blend mode and composing bitmap colour multipliers through the hierarchy. That may be another framework's semantics, not a Flight defect. Report in status what Flight does today and what would change; the owner decides.

## Design record only — do not build

- **A portable GPU package.** Plain-data buffers, textures, programs, render state and indexed draws over GL and wgpu. The open question is the shader language and its translation on web and native. Write the options and costs into a design record under `agents/`; this is the one exception to the code-only rule, and one builder writes it.
- **An AGAL bytecode importer.** Depends on the portable GPU package. Note in the same record what it would import into. The text assembler stays with the adapter.

## `TriangleBatch`

Decided with the owner 2026-12-08 and started the same day.

Flight's answer for GPU-drawn 2D content is by primitive: `QuadBatch` for many textured rectangles, `shape` for vector drawing, the custom-draw bracket for anything else. Textured triangles have no node. `skeleton2d` computes mesh-attachment vertices and nothing draws them, and a caller with a triangle list has only the software `drawTriangles` fallback or raw GPU calls.

- **A new node, `TriangleBatch`, in its own package `trianglebatch`,** the sibling of `QuadBatch`: vertices, texture coordinates, indices, one texture, optional per-vertex colour, with the usual node transform, alpha and blend. Bounds and hit testing from the vertices.
- **Renderers** in the three 2D renderer packages: batched on GL and wgpu, per-triangle drawing on canvas as the fallback.
- **The name is deliberate.** It is not called a mesh. `Mesh` stays the 3D node in `scene3d`, unsuffixed, and nothing in 3D is renamed. A 2D triangle batch is one draw call over one texture, without the geometry buffers, materials and lighting the word mesh implies. A node name should tell its dimension without a `2D` or `3D` suffix; the suffix is for concepts that truly exist in both worlds.
- **One underlying primitive:** drawing a textured 2D triangle list on GL and wgpu. `TriangleBatch`, the opt-in GPU handler for the stored shape `drawTriangles` command, and any skeleton renderer are three users of it. Build the primitive once.
- **Open for the design:** a fixed 2D vertex layout or reuse of the `meshgeometry` formats. The principal leans to the fixed layout.

## Custom shaders on the 2D batch nodes

Agreed with the owner 2026-12-08 and sent to the fleet the same day, with the builder's design feedback asked for before it is built.

Flight separates materials from geometry and rendering on purpose, and this uses that separation. A caller-supplied shader belongs on the nodes that are quads and triangles on the GPU, `QuadBatch` and `TriangleBatch`. It does not start on `shape` fills, which must also work on canvas and DOM and have no place to run a caller's shader.

What exists, lowest level up: the custom-draw bracket; quad material renderers registered by material kind on GL and wgpu; `CustomShaderEffect` (a plain descriptor with a shader key, named uniforms and named bitmap inputs, its source registered per backend); and `CustomShaderMaterial` in `materials`, with a shader key, named textures and named uniforms, on the 3D branch and consumed by the 3D renderers only.

The material contract already says a material is the same data everywhere and is drawn by whatever renderer the backend and pipeline register for its kind. So:

- **One `CustomShaderMaterial`, for 2D and 3D.** No second type and no new name. Its own fields are not dimensional. It becomes attachable to 2D nodes as well; how the inherited 3D trailer (alpha mode, alpha cutoff, blend mode, double-sided) is carried is the builder's call, with one name as the fixed requirement.
- **Named attribute streams live on the geometry,** not the material: optional data on `QuadBatch` (one entry per quad) and `TriangleBatch` (one per vertex), each a float array with a component count.
- **Source registered per backend and per pipeline, by key,** GLSL for GL and WGSL for wgpu. The same key may hold source for the mesh pipeline and for the batch pipeline. Flight does not cross-compile, so this does not wait on the shader-language question in the portable GPU record.
- **Missing source draws nothing.** A material whose key has no source registered for this backend and pipeline is a material with something wrong with it, like a node whose bitmap is missing: the node is not drawn, in 2D and 3D alike, and an `explain*` query and the guard layer say why. It does not substitute standard drawing or a placeholder colour. Canvas is the different case: it has no renderer for the kind at all, so the existing material rule applies and it draws the node with the standard material.
- **The shader is visual only.** The caller's vertex hook may change texture coordinates and attributes and may not move positions, so bounds and hit testing stay true. The fragment hook can sample the node's texture and the named textures at coordinates of its choosing.
- **A fixed contract with the stock batch shader:** Flight owns position, texture coordinate and transform, and exposes named hooks the caller's source fills in.
- **Opt-in and separately importable.** Callers who do not use it pay nothing.

Kept separate: offering GLSL-to-WGSL translation as another opt-in item. A GPU-only shader fill on `shape` may follow later.

## Stays with the adapter

Another framework's HTML and CSS text dialect, its stage mouse and event model, its asset manifest format, and its file API shape.

## Order

Items 1 and 2 first, on different builders: they are what native rendering parity waits on. Item 2 has landed. Within item 1: contract and host, then `flight-scene2d-canvas`, then the other two canvas crates. Item 10 in parallel as small landings. Then 3, 5, 9, then 4, 6, 7, 8. The design record whenever a builder is free.

## Acceptance

- A native program gets a canvas from a Flight host and renders rich text and gradient-filled shapes with no adapter code.
- The canvas contract is the same in Rust and TypeScript, the native host implements all of it, and the TypeScript canvas packages are emitted from Rust crates of the same names.
- A caller draws its own GPU content inside a Flight frame from Rust, TypeScript and C through the bracket.
- Each new capability is callable from Rust, TypeScript and C, with the census still at or below where it started.
- Each behaviour fix has a test in both languages.
- Integration records in status, per item: landed, or what remains.

## Defaults

Decide by the rules above and the design record, note the decision in status, and continue. Do not route questions to the principal.
