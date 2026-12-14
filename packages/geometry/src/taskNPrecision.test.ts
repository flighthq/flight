// Generated from crates/flight-geometry/tests/task_n_precision_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import { createMatrix, createVector2, getVector2Distance, matrixTransformPoint, multiplyMatrix } from './contract.ts';

describe('largeCoordinatePrecision', () => {
  it('preserves a small delta above the single precision integer limit', () => {
    const origin = createVector2(16_777_216, -16_777_216);
    const offset = createVector2(16_777_216.25, -16_777_216);
    expect(getVector2Distance(origin, offset)).toEqual(0.25);
  });
});

describe('matrixCompositionPrecision', () => {
  it('preserves sub unit translation through composition and transform', () => {
    const magnitude = 1_099_511_627_776;
    const base = createMatrix(1, 0, 0, 1, magnitude, -magnitude);
    const local = createMatrix(1, 0, 0, 1, 0.125, -0.25);
    let composed = createMatrix(1, 0, 0, 1, 0, 0);
    multiplyMatrix(composed, base, local);
    expect(composed.tx - base.tx).toEqual(0.125);
    expect(composed.ty - base.ty).toEqual(-0.25);
    const point = createVector2(0.25, 0.5);
    let transformed = createVector2(0, 0);
    matrixTransformPoint(transformed, composed, point);
    expect(transformed.x - base.tx).toEqual(0.375);
    expect(transformed.y - base.ty).toEqual(0.25);
  });
});
