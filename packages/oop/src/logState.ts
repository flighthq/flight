import type {
  LogLevel,
  LogSerializer,
  LogSink,
  LogSpan as LogSpanRaw,
  LogState as LogStateRaw,
} from '@flighthq/log/contract';
import { createLogState } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class LogState extends Entity {
  declare readonly raw: LogStateRaw;

  constructor(raw: LogStateRaw = createLogState()) {
    super(raw);
  }

  static create(): LogState {
    return new LogState(createLogState());
  }

  static override from(raw: LogStateRaw): LogState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LogState(raw);
    if (wrapper instanceof LogState) return wrapper;
    throw new TypeError('Cannot create LogState: the entity already has a different wrapper');
  }

  get channelLevels(): Map<string, LogLevel> {
    return this.raw.channelLevels;
  }

  set channelLevels(value: Map<string, LogLevel>) {
    this.raw.channelLevels = value;
  }

  get consoleLevel(): LogLevel {
    return this.raw.consoleLevel;
  }

  set consoleLevel(value: LogLevel) {
    this.raw.consoleLevel = value;
  }

  get groupDepth(): number {
    return this.raw.groupDepth;
  }

  set groupDepth(value: number) {
    this.raw.groupDepth = value;
  }

  get level(): LogLevel {
    return this.raw.level;
  }

  set level(value: LogLevel) {
    this.raw.level = value;
  }

  get nextSpanId(): number {
    return this.raw.nextSpanId;
  }

  set nextSpanId(value: number) {
    this.raw.nextSpanId = value;
  }

  get onceKeys(): Set<string> {
    return this.raw.onceKeys;
  }

  set onceKeys(value: Set<string>) {
    this.raw.onceKeys = value;
  }

  get redactionPaths(): string[] {
    return this.raw.redactionPaths;
  }

  set redactionPaths(value: string[]) {
    this.raw.redactionPaths = value;
  }

  get serializers(): Map<string, LogSerializer> {
    return this.raw.serializers;
  }

  set serializers(value: Map<string, LogSerializer>) {
    this.raw.serializers = value;
  }

  get sinks(): LogSink[] {
    return this.raw.sinks;
  }

  set sinks(value: LogSink[]) {
    this.raw.sinks = value;
  }

  get spans(): LogSpanRaw[] {
    return this.raw.spans;
  }

  set spans(value: LogSpanRaw[]) {
    this.raw.spans = value;
  }
}
