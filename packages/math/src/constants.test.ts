// Generated from crates/flight-math/tests/constants_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import {
  CIRCLE_KAPPA,
  DEG_TO_RAD,
  EPSILON,
  HALF_PI,
  RAD_TO_DEG,
  TAU,
  circleKappa,
  epsilon,
  halfPi,
  tau,
} from './contract.ts';

function assertClose(actual: number, expected: number, digits: number): void {
  const diff = Math.abs(actual - expected);
  const tsBound = 0.5 * Math.pow(10, -digits);
  const limit = Math.max(tsBound, 4 * Number.EPSILON * Math.max(Math.abs(expected), 1));
  expect(diff <= limit, `expected ${expected}, got ${actual} (diff: ${diff}, limit: ${limit})`).toBe(true);
}

describe('circleKappa', () => {
  it('equals four thirds of the square root of two less one', () => {
    const expected = (4 * (Math.sqrt(2) - 1)) / 3;
    const bound = 4 * Number.EPSILON * Math.max(Math.abs(expected), 1);
    expect(circleKappa()).toEqual(CIRCLE_KAPPA);
    expect(Math.abs(circleKappa() - expected) <= bound).toBe(true);
  });
  it('sweeps a unit quarter circle when used as the cubic control distance', () => {
    const radiusAt = (t: number): number => {
      const u = 1 - t;
      const x = u * u * u + 3 * u * u * t + 3 * u * t * t * CIRCLE_KAPPA;
      const y = 3 * u * u * t * CIRCLE_KAPPA + 3 * u * t * t + t * t * t;
      return Math.sqrt(x * x + y * y);
    };
    const samples = [0, 0.25, 0.5, 0.75, 1];
    for (const t of samples) {
      assertClose(radiusAt(t), 1, 3);
    }
  });
});

describe('degToRadConstant', () => {
  it('converts 180 degrees to pi', () => {
    assertClose(180 * DEG_TO_RAD, Math.PI, 10);
  });
  it('converts 360 degrees to two pi', () => {
    assertClose(360 * DEG_TO_RAD, Math.PI * 2, 10);
  });
});

describe('epsilon', () => {
  it('is a positive number', () => {
    expect(epsilon()).toEqual(EPSILON);
    expect(epsilon()).toEqual(1e-6);
    expect(epsilon() > 0).toBe(true);
  });
  it('is smaller than 1e minus 5', () => {
    expect(epsilon() < 1e-5).toBe(true);
  });
});

describe('halfPi', () => {
  it('equals pi over 2', () => {
    expect(halfPi()).toEqual(HALF_PI);
    assertClose(halfPi(), Math.PI / 2, 10);
  });
});

describe('radToDegConstant', () => {
  it('converts pi radians to 180 degrees', () => {
    assertClose(Math.PI * RAD_TO_DEG, 180, 10);
  });
  it('is the reciprocal of deg to rad', () => {
    assertClose(RAD_TO_DEG * DEG_TO_RAD, 1, 10);
  });
});

describe('tau', () => {
  it('equals two pi', () => {
    expect(tau()).toEqual(TAU);
    assertClose(tau(), Math.PI * 2, 10);
  });
});
