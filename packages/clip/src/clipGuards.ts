// Generated from crates/flight-clip/src/clip_guards.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { LogState } from '@flighthq/log/contract';

import { logClipWarning } from './clipLog.ts';
import {
  createClipRegionFromContours,
  explainClipRegionContours,
  releaseClipRegion,
  setClipRegionToContours,
} from './clipRegion.ts';
import { isClipRegionReleased } from './clipRegionRuntime.ts';
import { getClipRegionContoursReasonString } from './clipRegionStrings.ts';
import type { ClipGuards, ClipRegion, PathWinding } from './types.ts';

const DOUBLE_RELEASE_MESSAGE =
  'releaseGuardedClipRegion: this region is already in the pool, so this second release was refused and the region was left as it is. Releasing it twice would let two later acquireClipRegion calls hand back the same object, aliasing their clips. Every acquireClipRegion pairs with exactly one release, and the region must not be used after release.' as const;

/**
 * Creates the opt-in clip diagnostics value. The clock is captured now but sampled only when a
 * guarded entry point reports a misuse.
 */
export function createClipGuards(logState: Readonly<LogState>, clock: () => number): ClipGuards {
  let out: ClipGuards = allocateEntity<ClipGuards>();
  initializeClipGuards(out, logState, clock);
  return out;
}

/**
 * Creates a region from contours like `createClipRegionFromContours`, first warning once per
 * reason through `guards` when a contour is invalid.
 */
export function createGuardedClipRegionFromContours(
  guards: Readonly<ClipGuards>,
  contours: Readonly<number[][]>,
  winding: PathWinding,
): ClipRegion {
  reportInvalidClipRegionContours(guards, 'createGuardedClipRegionFromContours', contours);
  return createClipRegionFromContours(contours, winding);
}

export function initializeClipGuards(out: ClipGuards, logState: Readonly<LogState>, clock: () => number): void {
  out.logState = logState;
  out.clock = clock;
}

/**
 * Releases `clip` to the pool like `releaseClipRegion`, with two checks the plain release does
 * not make. A region already in the pool is reported once through `guards` and left untouched:
 * it is neither modified nor enqueued again. A first, valid release empties the region (empty
 * rectangle, no contours, version bumped) before pooling it, so a caller still holding it reads
 * empty results rather than stale geometry, and `explainClipRegion` reports it released until
 * it is acquired again. Once the pool hands the object out again, an old holder is an alias of the
 * new owner and nothing can tell them apart; there is no per-operation use-after-release warning.
 */
export function releaseGuardedClipRegion(guards: Readonly<ClipGuards>, clip: ClipRegion): void {
  if (isClipRegionReleased(clip)) {
    logClipWarning(guards.logState, guards.clock(), 'clip:double-release', DOUBLE_RELEASE_MESSAGE);
    return;
  }
  {
    const region: EntityConstruction<ClipRegion> = clip;
    region.rect.x = 0.0;
    region.rect.y = 0.0;
    region.rect.width = 0.0;
    region.rect.height = 0.0;
    region.contours = null;
    region.winding = 'nonZero';
    region.version = (region.version + 1) >>> 0;
  }
  releaseClipRegion(clip);
}

function reportInvalidClipRegionContours(
  guards: Readonly<ClipGuards>,
  entry: string,
  contours: Readonly<number[][]>,
): void {
  const explanation = explainClipRegionContours(contours);
  if (explanation === null) {
    return;
  }
  const reason = getClipRegionContoursReasonString(explanation.reason);
  const key = `clip:invalid-contour:${reason}`;
  const message = `${entry}: contour ${explanation.contourIndex} has ${explanation.coordinateCount} coordinates (${reason}). Contours require at least three complete x/y pairs.`;
  logClipWarning(guards.logState, guards.clock(), key, message);
}

/**
 * Sets `out` to contours like `setClipRegionToContours`, first warning once per reason through
 * `guards` when a contour is invalid.
 */
export function setGuardedClipRegionToContours(
  guards: Readonly<ClipGuards>,
  out: ClipRegion,
  contours: Readonly<number[][]>,
  winding: PathWinding,
): void {
  reportInvalidClipRegionContours(guards, 'setGuardedClipRegionToContours', contours);
  setClipRegionToContours(out, contours, winding);
}
