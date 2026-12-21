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

// Installs opt-in unmapped-paint diagnostics: each paint a nine-slice mapping leaves unmapped warns
// once, naming its key. The mapper stays logger-free; an application that omits this module sheds
// @flighthq/log and every byte of the warning text. Warnings go to the caller-owned `logState`,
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
  });
  _enabled = true;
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

let _enabled = false;
