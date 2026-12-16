import type {
  FileLogSink as FileLogSinkRaw,
  FileLogSinkDestroyOutcome,
  FileLogSinkOptions,
  LogSink,
  LogState as LogStateRaw,
  LogTransport,
} from '@flighthq/log/contract';
import { createFileLogSink, destroyFileLogSink } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';

export class FileLogSink extends Entity {
  declare readonly raw: FileLogSinkRaw;

  constructor(raw: FileLogSinkRaw) {
    super(raw);
  }

  static create(
    state: LogState | Readonly<LogStateRaw>,
    transport: LogTransport,
    options?: Readonly<FileLogSinkOptions>,
  ): FileLogSink {
    return new FileLogSink(createFileLogSink(state instanceof Entity ? state.raw : state, transport, options));
  }

  static override from(raw: FileLogSinkRaw): FileLogSink {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FileLogSink(raw);
    if (wrapper instanceof FileLogSink) return wrapper;
    throw new TypeError('Cannot create FileLogSink: the entity already has a different wrapper');
  }

  get sink(): LogSink {
    return this.raw.sink;
  }

  destroy(state: LogState | LogStateRaw): Promise<FileLogSinkDestroyOutcome> {
    return destroyFileLogSink(state instanceof Entity ? state.raw : state, this.raw);
  }
}
