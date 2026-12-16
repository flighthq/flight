import type { LogSpan as LogSpanRaw, LogState as LogStateRaw } from '@flighthq/log/contract';
import { createLogSpan, enterLogSpan, exitLogSpan } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';

export class LogSpan extends Entity {
  declare readonly raw: LogSpanRaw;

  constructor(raw: LogSpanRaw) {
    super(raw);
  }

  static create(state: LogState | LogStateRaw): LogSpan {
    return new LogSpan(createLogSpan(state instanceof Entity ? state.raw : state));
  }

  static override from(raw: LogSpanRaw): LogSpan {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LogSpan(raw);
    if (wrapper instanceof LogSpan) return wrapper;
    throw new TypeError('Cannot create LogSpan: the entity already has a different wrapper');
  }

  get channel(): string | null {
    return this.raw.channel;
  }

  set channel(value: string | null) {
    this.raw.channel = value;
  }

  get fields(): Readonly<Record<string, unknown>> {
    return this.raw.fields;
  }

  set fields(value: Readonly<Record<string, unknown>>) {
    this.raw.fields = value;
  }

  get id(): number {
    return this.raw.id;
  }

  set id(value: number) {
    this.raw.id = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  enter(state: LogState | LogStateRaw): void {
    enterLogSpan(state instanceof Entity ? state.raw : state, this.raw);
  }

  exit(state: LogState | LogStateRaw): void {
    exitLogSpan(state instanceof Entity ? state.raw : state, this.raw);
  }
}
