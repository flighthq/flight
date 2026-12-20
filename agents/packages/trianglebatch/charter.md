---
package: '@flighthq/trianglebatch'
role: package
crate: flighthq-trianglebatch
draft: true
lastDirection: null
review: ./review.md
assessment: ./assessment.md
status: ./status.md
---

# trianglebatch — Charter

## What it is

Groups indexed triangles, texture coordinates and optional vertex colors for 2D drawing.

## North star

Keep geometry and local bounds usable independently of a renderer.

## Boundaries

The batch owns vertex data and invalidation. Scene renderers submit the triangles.

## Decisions

None recorded.

## Open directions

None recorded.
