# flight-host-canvas

Native Canvas 2D for Flight. A native canvas host lends one `HostCanvasCapability` whose surfaces
are offscreen drawables with a real `CanvasRenderingContext2D`, the native counterpart of the web
host's `HTMLCanvasElement` surfaces.

`createSurface(width, height)` allocates a transparent drawable of that many device pixels and
acquires its 2D context, `destroySurface` frees the backing store, and `release` holds nothing. The
host has no presentation of its own, so `create` (a drawable inside a window) is absent; a window
host supplies windowed drawables.

The drawing calls follow the DOM canvas: state is saved and restored, paths are built with
`beginPath`/`moveTo`/`lineTo`/`rect`, `clip` intersects the clip with the current path, fills and
strokes take CSS colors (`rgba()`, `rgb()`, `#rrggbb`, `#rrggbbaa`, `transparent`), and an
unparseable style leaves the previous one in place. `readNativeCanvasSurfacePixels` reads a
surface's pixels back as straight-alpha RGBA rows.

The rasterizer is tiny-skia, held behind private types: no tiny-skia type appears in the API.
