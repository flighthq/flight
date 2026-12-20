---
package: '@flighthq/compression-wasm'
role: package
crate: flighthq-compression-wasm
draft: true
lastDirection: null
review: ./review.md
assessment: ./assessment.md
status: ./status.md
---

# compression-wasm — Charter

## What it is

Provides WebAssembly implementations of Deflate, zlib and LZMA operations.

## North star

Keep compressed streams interoperable with the portable codecs.

## Boundaries

This package initializes the module and exposes byte operations. Container parsing belongs to format packages.

## Decisions

None recorded.

## Open directions

None recorded.
