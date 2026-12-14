// Generated from crates/flight-clip/src/lib.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

export * from './contract.clip-types.ts';
export {
  createClipGuards,
  createGuardedClipRegionFromContours,
  initializeClipGuards,
  releaseGuardedClipRegion,
  setGuardedClipRegionToContours,
} from './clipGuards.ts';
export {
  acquireClipRegion,
  clipRegionContainsClipRegion,
  clipRegionContainsPoint,
  clipRegionContainsRectangle,
  clipRegionIntersectsClipRegion,
  clipRegionIntersectsRectangle,
  cloneClipRegion,
  copyClipRegion,
  createClipRegionFromContours,
  createClipRegionFromRectangle,
  equalsClipRegion,
  explainClipRegion,
  explainClipRegionContours,
  getClipRegionBounds,
  initializeClipRegionFromContours,
  initializeClipRegionFromRectangle,
  intersectClipRegions,
  invalidateClipRegion,
  isClipRegionEmpty,
  isClipRegionRectangular,
  normalizeClipRegion,
  releaseClipRegion,
  setClipRegionToContours,
  setClipRegionToRectangle,
  transformClipRegion,
  unionClipRegions,
} from './clipRegion.ts';
export {
  createClipRegionFromCircle,
  createClipRegionFromEllipse,
  createClipRegionFromPath,
  createClipRegionFromRoundedRectangle,
  initializeClipRegionFromPath,
} from './clipRegionShapes.ts';
