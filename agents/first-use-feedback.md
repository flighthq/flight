# First-use feedback: a small 2D game built on 0.7.0 (approved 2026-12-20)

A small 2D web game was built on the published 0.7.0 packages by an agent told to use only APIs it could
verify in the installed package. It used about 35 functions, rebuilt one shape per frame, and did text,
storage, haptics, input mapping and hit testing by hand, most of which Flight already ships. Each claim
below was checked against base. This is the contract for the resulting work; outcomes go in status.

## 1. One colour convention: packed RGBA, no separate alpha (owner ruling)

A colour is one packed `0xRRGGBBAA` value everywhere. Remove the separate alpha from every shape
command that takes a colour:

- solid fill and line style lose their `alpha` parameter;
- gradient fill and gradient line style lose `alphas`; each stop's alpha is in its packed colour;
- the recorded command stream drops the field, and every reader of it (the four 2D renderers, bounds,
  hit testing, the flat command buffer, the format codecs, the nine-slice mapper) follows;
- sweep the rest of the SDK for the same pattern (a colour parameter beside an alpha parameter) and
  list what is found in status before changing anything outside the shape packages.

Rust is the source; TypeScript, C and Haxe follow. This is a breaking change and needs no migration
path. Importers that read formats with separate alpha pack it at the import boundary.

## 2. Line style signature

`append_shape_line_style(shape, thickness, color)` with both required and no default before a required
parameter. Pixel hinting, scale mode, caps, joints and miter limit move into one plain options record
passed as an optional last argument, with the current defaults. Add an explicit verb that ends the
stroke (no stroke for the commands that follow) so a zero thickness is not the way to turn it off.
Stroke state continues to carry across fills until changed; say so in the function's documentation.
Give the gradient line style the same shape.

## 3. Web pointer coordinates are canvas-local

The web input ingress emits viewport coordinates and nothing subtracts the canvas position, so
interaction mis-hits for any canvas not at the viewport origin or scaled by CSS. Pointer coordinates
delivered for a surface are local to that surface, in its logical units, under CSS scaling, letterboxing
and device pixel ratio. Fix it where the event is produced, not by documenting a caller duty. Test a
canvas that is offset, CSS-scaled and on a ratio-2 display. Correct the README interaction sample.

## 4. The map ships with the package

1. An API index inside the published SDK package, generated from the same source as `npm run api`: every
   package with a one-line purpose, and every public function with its signature, grouped so a reader
   can go from a need ("draw text", "save a setting", "vibrate") to a function. Plain text, readable by
   an agent without tooling, at a stable documented path. Include the keyword-to-package lookup that
   already exists for agents.
2. A cookbook for a small 2D game in the same place: setup, a shape that is cleared and redrawn, text
   labels, pointer input with the interaction manager, tweens on game time and real time, generated
   sound, saved preferences, haptics. Each recipe is compiled and run by a test.
3. State the colour format at the point of use: in the README beside the first colour literal, and in
   the documentation of every parameter that takes a colour. Name the packing helper there.
4. A short pre-1.0 stability statement in the README: what may change between minor versions and where
   changes are recorded.

## 5. Setup

1. A one-call canvas render preset in TypeScript and Rust, matching the wgpu and GL presets.
2. Canvas creation does not leave half the device-pixel-ratio work to the caller, and does not set a
   CSS size the caller must override. Propose the shape in status first: the rule is that the caller
   states logical size and ratio once, and nothing is scaled behind their back.
3. A fit-to-container helper for a web canvas (contain and cover), explicit and called by the caller on
   resize, whose result the pointer mapping of item 3 honours.

## 6. Small additions

1. Hit slop on the interaction manager: a minimum target size or padding in logical pixels, nearest
   target wins among overlaps.
2. Whole-shape export to SVG markup (fills, strokes, gradients), beside the existing path-data
   formatter, in the shape formats package.
3. An audio unlock helper on the web host that resumes a suspended device on the next user gesture, as
   well as creating it on first use.
4. Document that tween overwrite is per property.

## Order

3 is a defect and goes first. 1 and 2 land together, once, since they touch the same command stream.
4 next. 5 and 6 as builders free up.
