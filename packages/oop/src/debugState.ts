import type {
  DebugOptions,
  DebugState as DebugStateRaw,
  DebugSubsystemHooks,
  DebugSubsystemName,
} from '@flighthq/debug/contract';
import {
  beginDebugSpan,
  createDebugState,
  disableDebug,
  enableDebug,
  isDebugEnabled,
  markDebugFrame,
  measureDebugSpan,
  registerDebugSubsystem,
  unregisterDebugSubsystem,
} from '@flighthq/debug/contract';
import type { LogLevel, LogSink, LogState as LogStateRaw, LogStateRef, LogTimer } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';

export class DebugState extends Entity {
  declare readonly raw: DebugStateRaw;

  constructor(raw: DebugStateRaw = createDebugState()) {
    super(raw);
  }

  static create(): DebugState {
    return new DebugState(createDebugState());
  }

  static override from(raw: DebugStateRaw): DebugState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DebugState(raw);
    if (wrapper instanceof DebugState) return wrapper;
    throw new TypeError('Cannot create DebugState: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get enabledSubsystems(): Readonly<DebugSubsystemHooks>[] {
    return this.raw.enabledSubsystems;
  }

  set enabledSubsystems(value: Readonly<DebugSubsystemHooks>[]) {
    this.raw.enabledSubsystems = value;
  }

  get frameNumber(): number {
    return this.raw.frameNumber;
  }

  set frameNumber(value: number) {
    this.raw.frameNumber = value;
  }

  get installedSink(): LogSink | null {
    return this.raw.installedSink;
  }

  set installedSink(value: LogSink | null) {
    this.raw.installedSink = value;
  }

  get savedChannelLevels(): Map<string, LogLevel | null> {
    return this.raw.savedChannelLevels;
  }

  set savedChannelLevels(value: Map<string, LogLevel | null>) {
    this.raw.savedChannelLevels = value;
  }

  get savedGlobalLevel(): LogLevel {
    return this.raw.savedGlobalLevel;
  }

  set savedGlobalLevel(value: LogLevel) {
    this.raw.savedGlobalLevel = value;
  }

  get subsystems(): Map<string, Readonly<DebugSubsystemHooks>> {
    return this.raw.subsystems;
  }

  set subsystems(value: Map<string, Readonly<DebugSubsystemHooks>>) {
    this.raw.subsystems = value;
  }

  /**
   * Opens a named timing span only while a debug session is active (TS `beginDebugSpan`): a running
   * `LogTimer` to hand to `endDebugSpan`, or TypeScript `null` when debug is disabled (nothing is
   * allocated).
   */
  beginSpan(nowMs: number, name: string, channel?: string | null): LogTimer | null {
    return beginDebugSpan(this.raw, nowMs, name, channel);
  }

  disable(logState: LogState | LogStateRaw): void {
    disableDebug(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  enable(logState: LogState | LogStateRaw, options?: Readonly<DebugOptions>): void {
    enableDebug(this.raw, logState instanceof Entity ? logState.raw : logState, options);
  }

  isEnabled(): boolean {
    return isDebugEnabled(this.raw);
  }

  /**
   * Emits a frame-boundary marker while a debug session is active (TS `markDebugFrame`): a Debug entry
   * `{ frame: label }`, or, unlabeled, the next value of the state's ascending frame counter, which a
   * new session does not reset. A no-op, with no counter advance, when debug is disabled.
   */
  markFrame(logState: LogState | Readonly<LogStateRef>, nowMs: number, label?: string, channel?: string | null): void {
    markDebugFrame(this.raw, logState instanceof Entity ? logState.raw : logState, nowMs, label, channel);
  }

  /**
   * Times a synchronous function as one span while a debug session is active (TS
   * `measureDebugSpan`) and returns its result. With debug disabled the function still runs and only
   * the timing is skipped. The span is closed, and its entry emitted, even when the function throws
   * (the source's throw), and the panic then resumes. `clock` is read once when the span opens and
   * once when it closes.
   */
  measureSpan<T>(
    logState: LogState | Readonly<LogStateRef>,
    clock: () => number,
    name: string,
    fn: () => T,
    channel?: string | null,
  ): T {
    return measureDebugSpan(this.raw, logState instanceof Entity ? logState.raw : logState, clock, name, fn, channel);
  }

  registerSubsystem(name: DebugSubsystemName, hooks: Readonly<DebugSubsystemHooks>): void {
    registerDebugSubsystem(this.raw, name, hooks);
  }

  unregisterSubsystem(name: DebugSubsystemName): boolean {
    return unregisterDebugSubsystem(this.raw, name);
  }
}
