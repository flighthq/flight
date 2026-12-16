import type {
  CommandPropertyEntry,
  SetNodePropertyCommand as SetNodePropertyCommandRaw,
} from '@flighthq/command/contract';
import {
  SetNodePropertyCommandKind,
  createSetNodePropertyCommand,
  createSetNodePropertyCommandBatch,
} from '@flighthq/command/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Command } from './command.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Node } from './node.ts';

export class SetNodePropertyCommand extends Command {
  static {
    registerEntityClass(SetNodePropertyCommandKind, SetNodePropertyCommand);
  }

  declare readonly raw: SetNodePropertyCommandRaw;

  constructor(raw: SetNodePropertyCommandRaw) {
    super(raw);
  }

  static create(
    label: string,
    target: Node | NodeAny,
    property: string,
    value: unknown,
    mergeWindow?: number,
    time?: number,
  ): SetNodePropertyCommand {
    return new SetNodePropertyCommand(
      createSetNodePropertyCommand(
        label,
        target instanceof Entity ? target.raw : target,
        property,
        value,
        mergeWindow,
        time,
      ),
    );
  }

  static createBatch(
    label: string,
    entries: readonly Readonly<{ property: string; target: NodeAny; value: unknown }>[],
    mergeWindow?: number,
    time?: number,
  ): SetNodePropertyCommand {
    return SetNodePropertyCommand.from(createSetNodePropertyCommandBatch(label, entries, mergeWindow, time));
  }

  static override from(raw: SetNodePropertyCommandRaw): SetNodePropertyCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SetNodePropertyCommand
        ? (new Class(raw) as SetNodePropertyCommand)
        : new SetNodePropertyCommand(raw);
    }
    if (wrapper instanceof SetNodePropertyCommand) return wrapper;
    throw new TypeError('Cannot create SetNodePropertyCommand: the entity already has a different wrapper');
  }

  get entries(): readonly CommandPropertyEntry[] {
    return this.raw.entries;
  }

  get mergeWindow(): number {
    return this.raw.mergeWindow;
  }

  get time(): number {
    return this.raw.time;
  }
}
