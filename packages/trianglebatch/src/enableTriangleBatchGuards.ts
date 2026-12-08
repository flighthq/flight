import { getEntityUid } from '@flighthq/entity/contract';
import type { LogState } from '@flighthq/log/contract';
import { logOnce } from '@flighthq/log/contract';
import { LogLevel } from '@flighthq/log/contract';

import { setTriangleBatchGuard } from './triangleBatch.ts';
import type { TriangleBatch, TriangleBatchExplanation } from './types.ts';

export function areTriangleBatchGuardsEnabled(): boolean {
  return _enabled;
}

export function disableTriangleBatchGuards(): void {
  setTriangleBatchGuard(null);
  _enabled = false;
}

// Installs opt-in diagnostics for batches whose index data draws less than it holds: indices naming no live
// vertex, or a partial trailing triangle. Bounds computation reports them; the batch code itself stays
// logger-free, so an application that omits this module sheds @flighthq/log and the warning text. Warnings
// go to the caller-owned `logState`, stamped with `nowMs`, the caller's clock reading at enable.
export function enableTriangleBatchGuards(logState: LogState, nowMs: number): void {
  setTriangleBatchGuard((source, explanation) => warnOnTriangleBatch(logState, nowMs, source, explanation));
  _enabled = true;
}

function warnOnTriangleBatch(
  logState: LogState,
  nowMs: number,
  source: Readonly<TriangleBatch>,
  explanation: Readonly<TriangleBatchExplanation>,
): void {
  const uid = getEntityUid(source);
  logOnce(
    logState,
    nowMs,
    `trianglebatch:${explanation.status}:${uid}`,
    LogLevel.Warn,
    {
      message:
        explanation.status === 'out-of-range-indices'
          ? `TriangleBatch ${uid} has ${explanation.outOfRangeIndexCount} indices naming no vertex below vertexCount; the triangles using them are not drawn.`
          : `TriangleBatch ${uid} has ${explanation.partialTriangleIndexCount} indices past its last whole triangle; they draw nothing.`,
      outOfRangeIndexCount: explanation.outOfRangeIndexCount,
      partialTriangleIndexCount: explanation.partialTriangleIndexCount,
    },
    'trianglebatch',
  );
}

let _enabled = false;
