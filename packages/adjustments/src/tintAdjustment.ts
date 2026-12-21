import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';

import { initializeColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { TintAdjustment } from './types.ts';

/**
 * Creates a multiply tint by `rgba`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`): each channel is
 * scaled by that byte / 255, so 0xffffffff leaves content unchanged.
 */
export function createTintAdjustment(rgba: number): TintAdjustment {
  const out = allocateEntity<TintAdjustment>();
  initializeTintAdjustment(out, rgba);
  return out;
}

// Builds a diagonal-affine tint from a packed `0xRRGGBBAA` color: each channel scale is that byte
// divided by 255, with zero bias and no channel mixing. Matrix-tier, so it fuses with other adjustments
// and folds through the diagonal fast path. The rgba-ergonomic entry that keeps a tint a single authored
// value; use createColorScaleBiasAdjustment when an explicit per-channel scale/bias bridge is clearer.
export function initializeTintAdjustment(out: EntityConstruction<TintAdjustment>, rgba: number): void {
  const redScale = ((rgba >>> 24) & 0xff) / 255;
  const greenScale = ((rgba >>> 16) & 0xff) / 255;
  const blueScale = ((rgba >>> 8) & 0xff) / 255;
  const alphaScale = (rgba & 0xff) / 255;
  // prettier-ignore
  const colorMatrix = new Float32Array([
    redScale, 0, 0, 0, 0,
    0, greenScale, 0, 0, 0,
    0, 0, blueScale, 0, 0,
    0, 0, 0, alphaScale, 0,
  ]);
  initializeColorMatrixAdjustment(out, 'TintAdjustment', colorMatrix);
}
