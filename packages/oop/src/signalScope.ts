import type {
  SignalConnection as SignalConnectionRaw,
  SignalScope as SignalScopeRaw,
} from '@flighthq/signals/contract';
import { createSignalScope, disconnectSignalScope } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SignalScope extends Entity {
  declare readonly raw: SignalScopeRaw;

  constructor(raw: SignalScopeRaw = createSignalScope()) {
    super(raw);
  }

  static create(): SignalScope {
    return new SignalScope(createSignalScope());
  }

  static override from(raw: SignalScopeRaw): SignalScope {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SignalScope(raw);
    if (wrapper instanceof SignalScope) return wrapper;
    throw new TypeError('Cannot create SignalScope: the entity already has a different wrapper');
  }

  get connections(): SignalConnectionRaw[] {
    return this.raw.connections;
  }

  set connections(value: SignalConnectionRaw[]) {
    this.raw.connections = value;
  }

  /**
   * Tears down every tracked connection in the scope and empties it (TS `disconnectSignalScope`).
   * The list is emptied before the loop so a re-entrant call sees nothing to do; each disconnect
   * is idempotent, so a member already torn down through its own handle, a once member that
   * already fired, and a duplicate listing all cost one no-op.
   */
  disconnect(): void {
    disconnectSignalScope(this.raw);
  }
}
