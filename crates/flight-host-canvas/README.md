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

Fill and stroke styles are CSS colors, gradients or patterns. `createLinearGradient` and
`createRadialGradient` paint in user space at the time they paint; stops added after a gradient is
set as a style still paint, sort stably by offset (so stops sharing one make a hard edge), and an
offset outside `[0, 1]` or an unparseable color adds nothing. A gradient with no stops, ends that
meet or circles that coincide paints nothing, and one stop paints its color everywhere. Two
concentric circles take the inner radius exactly; circles that are not concentric take it as zero
(a focal gradient). `createPattern` copies the image's pixels as they are at creation, repeats them
along the axes its `repetition` names and paints nothing beyond the image along the others; it is
filtered as images are. Text fills through its glyph coverage, so gradient and pattern text paints.

`globalCompositeOperation` takes every DOM operator. The operators that also clear the
destination outside what they draw (`source-in`, `source-out`, `destination-in`,
`destination-atop`, `copy`) composite the drawing's whole-canvas image, inside the clip, as the
DOM does. `getImageData` and `putImageData` read and replace device pixels as straight-alpha RGBA
rows; `putImageData` ignores the transform, alpha, compositing and clip.

`filter` takes a CSS filter value: `none`, or a list of `blur`, `brightness`, `contrast`,
`drop-shadow`, `grayscale`, `hue-rotate`, `invert`, `opacity`, `saturate` and `sepia`, applied in
order to each drawing before it is clipped and composited. Lengths are device pixels, unaffected by
the transform; `blur` is the three-box approximation of a Gaussian with that standard deviation;
the color functions work on straight sRGB values; a `drop-shadow` without a color is black.
`url()` references name no document, so a value holding one, or any value that does not parse,
leaves the previous filter in place.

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

`letterSpacing` and `wordSpacing` take CSS lengths (absolute units, `em` of the font size, or a
bare zero): each drawn glyph advances by its own advance plus the letter spacing, and a space or
no-break space also by the word spacing, so `measureText().width` includes the spacing after the
last glyph. `direction` (`ltr`, `rtl`, `inherit` as `ltr`) decides which side `start` and `end`
align to; runs are not reordered. `measureText` also reports the ink extents
(`actualBoundingBoxAscent`/`Descent`, from the rows the glyphs actually cover) and the font
extents (`fontBoundingBoxAscent`/`Descent`), each measured from the line `textBaseline` names.

`createNativeCanvasTextShaper` makes a `HostTextShaperCapability` that measures with a private
canvas drawing the host's glyphs, the native counterpart of the web host's canvas text shaper: a
layout measured with it fills exactly the width the canvas then draws. `measureText` is the
canvas advance for the format's font and letter spacing; `getFontMetrics` takes the ascent and
descent from the font box and the cap height and x-height from the ink of `H` and `x`, with no line
gap, size-relative underline metrics and the font size as units per em. It shapes no runs.
Advances are cached per font, letter spacing and text (512 strings, oldest evicted first);
`clearNativeCanvasTextShaperCache` empties the cache after a face loads.

`createNativeCanvasImageHost` lends a `HostImageCapability` whose images this host's contexts
draw: bitmaps are copied into native canvas images (BGRA and premultiplied bitmaps converted to
straight RGBA), surfaces this host made are lent live, and URL images are fetched and decoded
through the net and decode capabilities it is given, by the same fetch layer the WGPU image host
uses (base64 PNG and JPEG data URLs, HTTP(S) PNG and JPEG). It also lends the resolver state that
measures its images and a bitmap readback capability that reads them back. Destroying it fails
later calls; images it issued stay drawable.

The rasterizer is tiny-skia, held behind private types: no tiny-skia type appears in the API.
