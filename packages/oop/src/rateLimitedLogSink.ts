import type {
  LogSink,
  RateLimitedLogSink as RateLimitedLogSinkRaw,
  RateLimitedLogSinkOptions,
} from '@flighthq/log/contract';
import { createRateLimitedLogSink } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RateLimitedLogSink extends Entity {
  declare readonly raw: RateLimitedLogSinkRaw;

  constructor(raw: RateLimitedLogSinkRaw) {
    super(raw);
  }

  static create(target: LogSink, options: Readonly<RateLimitedLogSinkOptions>): RateLimitedLogSink {
    return new RateLimitedLogSink(createRateLimitedLogSink(target, options));
  }

  static override from(raw: RateLimitedLogSinkRaw): RateLimitedLogSink {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RateLimitedLogSink(raw);
    if (wrapper instanceof RateLimitedLogSink) return wrapper;
    throw new TypeError('Cannot create RateLimitedLogSink: the entity already has a different wrapper');
  }

  get sink(): LogSink {
    return this.raw.sink;
  }
}
