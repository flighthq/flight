import { allocateEntity } from '@flighthq/entity/contract';
import { createSignal, emitSignal } from '@flighthq/signals/contract';

import { addLogSink } from './log.ts';
import type { LogState } from './log.ts';
import type { LogEntry, LogSignals, LogSink } from './types.ts';
import { LogLevel } from './types.ts';

// Installs a new log signals group on `state` as an ordinary sink and returns it. Each call installs
// its own group; remove one with removeLogSink(state, signals.sink). The signals receive entries in
// sink order, synchronously, like any other sink, and the core log carries no signal code unless this
// module is imported.
export function enableLogSignals(state: LogState): LogSignals {
  const onLogEntry = createSignal<Readonly<LogEntry>>();
  const onLogError = createSignal<Readonly<LogEntry>>();
  const sink: LogSink = (entry) => {
    emitSignal(onLogEntry, entry);
    if (entry.level === LogLevel.Error) emitSignal(onLogError, entry);
  };
  const signals = allocateEntity<LogSignals>();
  signals.onLogEntry = onLogEntry;
  signals.onLogError = onLogError;
  (signals as { sink: LogSink }).sink = sink;
  addLogSink(state, sink);
  return signals;
}
