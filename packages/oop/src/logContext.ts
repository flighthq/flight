import type { LogContext as LogContextRaw } from '@flighthq/log/contract';
import { createChildLogContext, createLogContext } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class LogContext extends Entity {
  declare readonly raw: LogContextRaw;

  constructor(raw: LogContextRaw = createLogContext()) {
    super(raw);
  }

  static create(): LogContext {
    return new LogContext(createLogContext());
  }

  static override from(raw: LogContextRaw): LogContext {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LogContext(raw);
    if (wrapper instanceof LogContext) return wrapper;
    throw new TypeError('Cannot create LogContext: the entity already has a different wrapper');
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

  createChild(fields: Readonly<Record<string, unknown>>, channel?: string | null): LogContext {
    return LogContext.from(createChildLogContext(this.raw, fields, channel));
  }
}
