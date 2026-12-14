import { connectSignal, disconnectSignal } from '@flighthq/signals/contract';
import type { Signal, SlotId } from '@flighthq/signals/contract';

import { addLogSink, createLogState, log, removeLogSink } from './log.ts';
import type { LogState } from './log.ts';
import { enableLogSignals } from './logSignals.ts';
import type { LogEntry, LogSignals } from './types.ts';
import { LogLevel } from './types.ts';

let state: LogState;

beforeEach(() => {
  state = createLogState();
});

describe('enableLogSignals', () => {
  it('installs a LogSignals group as an ordinary sink on the state', () => {
    const signals: LogSignals = enableLogSignals(state);

    expect(signals.onLogEntry).toBeDefined();
    expect(signals.onLogError).toBeDefined();
    expect(state.sinks).toEqual([signals.sink]);
  });

  it('installs a separate group on each call', () => {
    const a = enableLogSignals(state);
    const b = enableLogSignals(state);

    expect(a).not.toBe(b);
    expect(state.sinks).toEqual([a.sink, b.sink]);
  });

  it('types both signals by their entry payload and stops a slot disconnected by its SlotId', () => {
    const signals = enableLogSignals(state);
    expectTypeOf(signals.onLogEntry).toEqualTypeOf<Signal<Readonly<LogEntry>>>();
    expectTypeOf(signals.onLogError).toEqualTypeOf<Signal<Readonly<LogEntry>>>();
    const received: string[] = [];
    const id: SlotId = connectSignal(signals.onLogEntry, (entry: Readonly<LogEntry>) => {
      received.push(String(entry.data));
    });
    log(state, 0, LogLevel.Info, 'first');
    disconnectSignal(signals.onLogEntry, id);
    log(state, 0, LogLevel.Info, 'second');

    expect(received).toEqual(['first']);
  });

  it('fires onLogEntry for every emitted entry, in sink order', () => {
    const order: string[] = [];
    addLogSink(state, () => order.push('before'));
    const signals = enableLogSignals(state);
    connectSignal(signals.onLogEntry, (entry) => order.push(String(entry.data)));
    addLogSink(state, () => order.push('after'));
    log(state, 0, LogLevel.Info, 'via-signal');

    expect(order).toEqual(['before', 'via-signal', 'after']);
  });

  it('fires onLogError only for Error-level entries', () => {
    const signals = enableLogSignals(state);
    const errors: LogEntry[] = [];
    connectSignal(signals.onLogError, (entry) => errors.push({ ...entry }));
    log(state, 0, LogLevel.Info, 'not-error');
    log(state, 0, LogLevel.Error, 'is-error');

    expect(errors).toHaveLength(1);
    expect(errors[0].level).toBe(LogLevel.Error);
  });

  it('stops delivery once its sink is removed', () => {
    const signals = enableLogSignals(state);
    const received: LogEntry[] = [];
    connectSignal(signals.onLogEntry, (entry) => received.push({ ...entry }));
    removeLogSink(state, signals.sink);
    log(state, 0, LogLevel.Error, 'dropped');

    expect(received).toEqual([]);
  });
});
