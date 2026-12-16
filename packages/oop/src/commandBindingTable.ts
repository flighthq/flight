import type { CommandBindingTable as CommandBindingTableRaw } from '@flighthq/command/contract';
import { createCommandBindingTable } from '@flighthq/command/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CommandBindingTable extends Entity {
  declare readonly raw: CommandBindingTableRaw;

  constructor(raw: CommandBindingTableRaw = createCommandBindingTable()) {
    super(raw);
  }

  /** An empty command binding table. Every kind a history will dispatch must be registered into it. */
  static create(): CommandBindingTable {
    return new CommandBindingTable(createCommandBindingTable());
  }

  static override from(raw: CommandBindingTableRaw): CommandBindingTable {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CommandBindingTable(raw);
    if (wrapper instanceof CommandBindingTable) return wrapper;
    throw new TypeError('Cannot create CommandBindingTable: the entity already has a different wrapper');
  }

  get entries(): CommandBindingTableRaw['entries'] {
    return this.raw.entries;
  }

  get forEach(): CommandBindingTableRaw['forEach'] {
    return this.raw.forEach;
  }

  get get(): CommandBindingTableRaw['get'] {
    return this.raw.get;
  }

  get has(): CommandBindingTableRaw['has'] {
    return this.raw.has;
  }

  get keys(): CommandBindingTableRaw['keys'] {
    return this.raw.keys;
  }

  get size(): number {
    return this.raw.size;
  }

  get values(): CommandBindingTableRaw['values'] {
    return this.raw.values;
  }
}
