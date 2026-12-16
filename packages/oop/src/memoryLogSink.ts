import type { LogEntry, LogSink, MemoryLogSink as MemoryLogSinkRaw } from '@flighthq/log/contract';
import { clearMemoryLogSink, createMemoryLogSink, getMemoryLogSinkEntries } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MemoryLogSink extends Entity {
  declare readonly raw: MemoryLogSinkRaw;

  constructor(raw: MemoryLogSinkRaw) {
    super(raw);
  }

  static create(capacity: number): MemoryLogSink {
    return new MemoryLogSink(createMemoryLogSink(capacity));
  }

  static override from(raw: MemoryLogSinkRaw): MemoryLogSink {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MemoryLogSink(raw);
    if (wrapper instanceof MemoryLogSink) return wrapper;
    throw new TypeError('Cannot create MemoryLogSink: the entity already has a different wrapper');
  }

  get sink(): LogSink {
    return this.raw.sink;
  }

  clear(): void {
    clearMemoryLogSink(this.raw);
  }

  getEntries(out: LogEntry[]): void {
    getMemoryLogSinkEntries(out, this.raw);
  }
}
