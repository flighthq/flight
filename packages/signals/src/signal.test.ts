// Hand-maintained: crates/flight-signals/tests/signal_test.rs is target-native, like the module it covers.

import { initializeSignal } from '@flighthq/signals/contract';
import { describe, expect, it } from 'vitest';

import { connectSignal, createSignal, emitSignal, hasSignalSlots } from './contract.ts';
import type { SignalRaw } from './contract.ts';
import { installDefaultSignalEmitter } from './signal.ts';

describe('createSignal', () => {
  it('initializes with data none', () => {
    const signal: SignalRaw<void> = createSignal();
    expect(signal.data! === undefined).toBe(true);
  });
  it('initializes with no connected slots', () => {
    const signal: SignalRaw<void> = createSignal();
    expect(!hasSignalSlots(signal)).toBe(true);
  });
});

describe('initializeSignal', () => {
  // Rust-only: preserves emit and data cell handles
  it('reinstalls the default emitter after a custom callback', () => {
    let signal: SignalRaw<void> = createSignal();
    const customCalls = { value: 0 };
    const customCount = customCalls;
    signal.emit = (_unused0) => {
      customCount.value += 1;
    };
    initializeSignal(signal);
    emitSignal(signal, undefined);
    expect(customCalls.value).toEqual(0);
    const calls = { value: 0 };
    const count = calls;
    connectSignal(signal, (_unused0) => (count.value += 1), undefined);
    emitSignal(signal, undefined);
    expect(calls.value).toEqual(1);
  });
  it('is the construction initializer of create signal', () => {
    const signal: SignalRaw<void> = createSignal();
    connectSignal(signal, (_unused0) => {}, undefined);
    expect(hasSignalSlots(signal)).toBe(true);
    let reset: SignalRaw<void> = createSignal();
    connectSignal(reset, (_unused0) => {}, undefined);
    initializeSignal(reset);
    expect(!hasSignalSlots(reset)).toBe(true);
  });
});

describe('installDefaultSignalEmitter', () => {
  it('emits through the signal data and detaches once dispatch leaves no slots', () => {
    const signal: SignalRaw<number> = createSignal();
    const seen: number[] = [];
    connectSignal(signal, (value) => seen.push(value), { once: true });
    const custom = signal.emit;
    signal.emit = () => {};
    installDefaultSignalEmitter(signal);
    expect(signal.emit).not.toBe(custom);
    emitSignal(signal, 4);
    expect(seen).toEqual([4]);
    expect(signal.data).toBeUndefined();
    expect(hasSignalSlots(signal)).toBe(false);
  });
});
