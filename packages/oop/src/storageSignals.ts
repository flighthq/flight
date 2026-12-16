import type { StorageChange, StorageSignals as StorageSignalsRaw } from '@flighthq/preferences/contract';
import { createStorageSignals, detachStorage, disposeStorage } from '@flighthq/preferences/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class StorageSignals extends Entity {
  declare readonly raw: StorageSignalsRaw;

  constructor(raw: StorageSignalsRaw = createStorageSignals()) {
    super(raw);
  }

  static create(): StorageSignals {
    return new StorageSignals(createStorageSignals());
  }

  static override from(raw: StorageSignalsRaw): StorageSignals {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new StorageSignals(raw);
    if (wrapper instanceof StorageSignals) return wrapper;
    throw new TypeError('Cannot create StorageSignals: the entity already has a different wrapper');
  }

  get onChange(): Signal<Readonly<StorageChange>> {
    return this.raw.onChange;
  }

  set onChange(value: Signal<Readonly<StorageChange>>) {
    this.raw.onChange = value;
  }

  detach(): void {
    detachStorage(this.raw);
  }

  dispose(): void {
    disposeStorage(this.raw);
  }
}
