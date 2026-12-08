export {
  areTriangleBatchGuardsEnabled,
  disableTriangleBatchGuards,
  enableTriangleBatchGuards,
} from './enableTriangleBatchGuards.ts';
export {
  clearTriangleBatch,
  clearTriangleBatchColors,
  cloneTriangleBatch,
  computeTriangleBatchLocalBoundsRectangle,
  createTriangleBatch,
  enableTriangleBatchSignals,
  explainTriangleBatch,
  getTriangleBatchIndexCapacity,
  getTriangleBatchSignals,
  getTriangleBatchVertexCapacity,
  hitTestTriangleBatchPoint,
  hitTestTriangleBatchPointXY,
  invalidateTriangleBatch,
  reserveTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchColorRange,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
  setTriangleBatchUvRange,
} from './triangleBatch.ts';
export { TriangleBatchKind } from './types.ts';
export type {
  TriangleBatch,
  TriangleBatchCulling,
  TriangleBatchData,
  TriangleBatchExplanation,
  TriangleBatchRuntime,
  TriangleBatchSignals,
  TriangleBatchStatus,
} from './types.ts';
