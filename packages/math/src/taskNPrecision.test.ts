// Generated from crates/flight-math/tests/task_n_precision_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import { approxEqual, degToRad, lerp } from './contract.ts';

describe('anglePrecision', () => {
  it('preserves a sub single precision degree delta', () => {
    const delta = degToRad(180.000_000_001) - degToRad(180);
    expect(delta > 0).toBe(true);
    expect(delta < 0.000_000_001).toBe(true);
  });
});

describe('comparisonPrecision', () => {
  it('distinguishes values that single precision collapses', () => {
    const magnitude = 16_777_216;
    expect(!approxEqual(magnitude, magnitude + 0.25, 0.125)).toBe(true);
  });
});

describe('interpolationPrecision', () => {
  it('preserves a small interval at large magnitude', () => {
    const start = 16_777_216;
    const midpoint = lerp(start, start + 0.5, 0.5);
    expect(midpoint - start).toEqual(0.25);
  });
});
