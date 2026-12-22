import type { LogState } from '@flighthq/log/contract';
import { logOnce } from '@flighthq/log/contract';
import { LogLevel } from '@flighthq/log/contract';

import { setScale9ShapePaintGuard } from './scale9ShapeCommands.ts';
import { explainScale9ShapePaint } from './scale9ShapePaint.ts';

export function areScale9ShapePaintGuardsEnabled(): boolean {
  return _enabled;
}

export function disableScale9ShapePaintGuards(): void {
  setScale9ShapePaintGuard(null);
  _enabled = false;
}

// Installs opt-in unmapped-paint diagnostics: each paint a nine-slice mapping leaves unmapped or refuses,
// and each geometry it cannot cut under mapped paint, warns once, naming its key. The mapper stays
// logger-free; an application that omits this module sheds @flighthq/log and every byte of the warning
// text. Warnings go to the caller-owned `logState`,
// stamped with `nowMs`, the caller's clock reading at enable.
export function enableScale9ShapePaintGuards(logState: LogState, nowMs: number): void {
  setScale9ShapePaintGuard((source, mapper) => {
    const explanation = explainScale9ShapePaint(source, mapper);
    if (explanation.missingGrid) {
      warnOnUnmappedScale9ShapePaint(logState, nowMs, 'grid', 'the mapper names no grid; build it from one');
    }
    if (explanation.missingSplit) {
      warnOnUnmappedScale9ShapePaint(
        logState,
        nowMs,
        'split',
        'no paint handler is registered; call registerScale9ShapePaintCommands',
      );
    }
    for (const key of explanation.unmappedPaintKeys) {
      warnOnUnmappedScale9ShapePaint(logState, nowMs, key, 'it has no registered nine-slice paint handler');
    }
    for (const key of explanation.refusedPaintKeys) {
      warnOnRefusedScale9ShapePaint(logState, nowMs, key);
    }
    for (const key of explanation.unsplitGeometryKeys) {
      warnOnUnsplitScale9ShapeGeometry(logState, nowMs, key);
    }
  });
  _enabled = true;
}

function warnOnRefusedScale9ShapePaint(logState: LogState, nowMs: number, key: string): void {
  logOnce(
    logState,
    nowMs,
    `shape:scale9-paint-refused:${key}`,
    LogLevel.Warn,
    {
      message: `Nine-slice paint is refused ('${key}'): a radial gradient stroke stretched unevenly by the grid can only be drawn at line scale mode 'normal', so it is left out. Call explainScale9ShapePaint to inspect the stream.`,
      refusedPaint: key,
    },
    'shape',
  );
}

function warnOnUnmappedScale9ShapePaint(logState: LogState, nowMs: number, reasonKey: string, reason: string): void {
  logOnce(
    logState,
    nowMs,
    `shape:scale9-paint-unmapped:${reasonKey}`,
    LogLevel.Warn,
    {
      message: `Nine-slice paint is drawn unmapped ('${reasonKey}'): ${reason}. Call explainScale9ShapePaint to inspect the stream.`,
      unmappedPaint: reasonKey,
    },
    'shape',
  );
}

function warnOnUnsplitScale9ShapeGeometry(logState: LogState, nowMs: number, key: string): void {
  logOnce(
    logState,
    nowMs,
    `shape:scale9-geometry-unsplit:${key}`,
    LogLevel.Warn,
    {
      message: `Nine-slice paint is drawn unmapped over '${key}': the split cannot cut this geometry, so it is drawn whole under the authored paint. Call explainScale9ShapePaint to inspect the stream.`,
      unsplitGeometry: key,
    },
    'shape',
  );
}

let _enabled = false;
