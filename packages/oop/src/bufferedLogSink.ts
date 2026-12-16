import type { BufferedLogSink as BufferedLogSinkRaw, BufferedLogSinkOptions, LogSink } from '@flighthq/log/contract';
import { createBufferedLogSink } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class BufferedLogSink extends Entity {
  declare readonly raw: BufferedLogSinkRaw;

  constructor(raw: BufferedLogSinkRaw) {
    super(raw);
  }

  static create(target: LogSink, options?: Readonly<BufferedLogSinkOptions>): BufferedLogSink {
    return new BufferedLogSink(createBufferedLogSink(target, options));
  }

  static override from(raw: BufferedLogSinkRaw): BufferedLogSink {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BufferedLogSink(raw);
    if (wrapper instanceof BufferedLogSink) return wrapper;
    throw new TypeError('Cannot create BufferedLogSink: the entity already has a different wrapper');
  }

  get sink(): LogSink {
    return this.raw.sink;
  }
}
