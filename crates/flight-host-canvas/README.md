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

`globalCompositeOperation` takes every DOM operator. The operators that also clear the
destination outside what they draw (`source-in`, `source-out`, `destination-in`,
`destination-atop`, `copy`) composite the drawing's whole-canvas image, inside the clip, as the
DOM does. `getImageData` and `putImageData` read and replace device pixels as straight-alpha RGBA
rows; `putImageData` ignores the transform, alpha, compositing and clip.

`drawImage` draws image sources this host made: `getNativeCanvasSurfaceImageSource` lends a surface
(read live, so a surface can draw itself), and `createNativeCanvasImageSource` copies RGBA pixels.
The source rectangle clips to the image and the destination shrinks with it. A scaled image is
filtered as `imageSmoothingEnabled` and `imageSmoothingQuality` say (`low` and `medium`
bilinear, `high` bicubic), and an image that lands on whole pixels at its own size copies
unfiltered. Any other host image draws nothing.

Text comes from the glyph capabilities passed to `createNativeCanvasHost`, normally a text host's,
so `fillText` and `measureText` use the faces that host registered. `font` takes the CSS shorthand
(`[style] [weight] <size>px <family>`; the first family of a list is used), `textAlign` and
`textBaseline` take the DOM keywords, and each Unicode scalar draws its own glyph from the face's
outlines. Text is not shaped (no kerning or ligatures), and a scalar the face cannot map draws
nothing. Without glyph capabilities, text draws and measures nothing.

The rasterizer is tiny-skia, held behind private types: no tiny-skia type appears in the API.
