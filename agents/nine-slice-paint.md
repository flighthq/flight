# Nine-slice paint mapping (approved 2026-12-21)

Nine-slice on a vector shape maps geometry only. A gradient on a panel scaled four times ramps over
its original extent and pads; a bitmap fill tiles at its natural size instead of stretching in the
middle slices. The owner's ruling: nine-slice is not complete until paint is mapped too. This is the
contract; outcomes go in status.

## Definition

A nine-sliced shape looks as if it were drawn at its natural size, cut into nine regions by the grid,
and each region scaled independently. That holds for paint as well as outline. It is what a textured
nine-slice already does, and it is the test: rasterise the shape at natural size, nine-slice that
bitmap, and compare with the vector result, allowing for resampling in the stretched regions.

This is defined by that rule alone. No other framework's output is the target.

## Shape of the API: one endpoint, registered paint handlers

The mapper keeps its one mapping call and its open registry of per-command handlers. Paint mapping is
opted into by registration, so a caller who wants geometry only links none of it.

1. A nine-slice handler for each paint command: gradient fill, bitmap fill, gradient line style, and
   bitmap line style where one exists. A one-call preset registers all of them.
2. Not registered: paint passes through unchanged, exactly as today, and an `explain*` query reports
   that paint was left unmapped and names the missing handler. A guard-layer warning says the same.
3. Registered: paint is mapped piecewise. Geometry drawn under a paint that needs it is split at the
   slice boundaries, and each piece carries the paint transform of its region.
4. The splitting is a strategy held in one nullable slot on the mapper, installed by the paint
   registration. The core mapper tests that slot and nothing else; when it is empty no slicing code is
   reachable.
5. A solid fill or solid stroke never splits, whatever is registered: it maps point by point as today.
   Only geometry under a gradient or bitmap paint pays for slicing.
6. The scale-nine shape node uses the same call, so it gains paint mapping when the caller registers
   the handlers and needs no second kind or flag.

Rust first, in the crate that owns the mapper; TypeScript at parity; C and Haxe generated.

## Defaults

- Stroke thickness is unchanged by nine-slice, as today.
- Textured triangles are already correct (texture coordinates travel with vertices). The canvas
  renderer's missing mapper for triangle commands is the separate defect already assigned.
- A gradient or bitmap whose matrix is rotated or skewed is still mapped by the definition: split per
  region, transform per region. If a case cannot be represented, refuse it with an explanation rather
  than drawing it unmapped.

## The C surface

The C mapping function does not pass the state that holds the registry, so registered handlers,
including a caller's own, never run from C. Fix that in this work: one call from C maps a command list
with every registered handler applied, in place, with no round trip of the list through the caller.

## Proof

- The definition test above, for linear and radial gradients (axis-aligned and rotated), a bitmap
  fill, and a gradient stroke, on each 2D backend.
- A solid-fill shape maps to the identical command list with and without the paint handlers
  registered, and at the same cost.
- A size case shows a geometry-only caller's bundle is unchanged.
- A strict C proof maps a gradient-filled shape with the preset registered.

## Order

The C surface fix first, since it is a defect. Then gradient fill, bitmap fill, the stroke variants.
