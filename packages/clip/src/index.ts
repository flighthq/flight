// Generated from crates/flight-clip/src/lib.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

export { ClipRegionContoursReason, ClipRegionStatus } from './contract.ts';
export {
  acquireClipRegion,
  clipRegionContainsClipRegion,
  clipRegionContainsPoint,
  clipRegionContainsRectangle,
  clipRegionIntersectsClipRegion,
  clipRegionIntersectsRectangle,
  cloneClipRegion,
  copyClipRegion,
  createClipRegionFromCircle,
  createClipGuards,
  createClipRegionFromContours,
  createClipRegionFromEllipse,
  createClipRegionFromPath,
  createClipRegionFromRectangle,
  createClipRegionFromRoundedRectangle,
  createGuardedClipRegionFromContours,
  equalsClipRegion,
  explainClipRegion,
  explainClipRegionContours,
  getClipRegionBounds,
  intersectClipRegions,
  invalidateClipRegion,
  isClipRegionEmpty,
  isClipRegionRectangular,
  normalizeClipRegion,
  releaseClipRegion,
  releaseGuardedClipRegion,
  setClipRegionToContours,
  setClipRegionToRectangle,
  setGuardedClipRegionToContours,
  transformClipRegion,
  unionClipRegions,
} from './contract.ts';
export type {
  ClipGuards,
  ClipRegion,
  ClipRegionContoursExplanation,
  ClipRegionExplanation,
} from './contract.ts';
