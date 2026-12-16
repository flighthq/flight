import type { AddNodeChildCommand as AddNodeChildCommandRaw } from '@flighthq/command/contract';
import { AddNodeChildCommandKind, createAddNodeChildCommand } from '@flighthq/command/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Command } from './command.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node } from './node.ts';

export class AddNodeChildCommand extends Command {
  static {
    registerEntityClass(AddNodeChildCommandKind, AddNodeChildCommand);
  }

  declare readonly raw: AddNodeChildCommandRaw;

  constructor(raw: AddNodeChildCommandRaw) {
    super(raw);
  }

  /** Adds `child` to `parent`. `index` of `-1` appends. */
  static create(label: string, parent: Node | NodeAny, child: Node | NodeAny, index?: number): AddNodeChildCommand {
    return new AddNodeChildCommand(
      createAddNodeChildCommand(
        label,
        parent instanceof Entity ? parent.raw : parent,
        child instanceof Entity ? child.raw : child,
        index,
      ),
    );
  }

  static override from(raw: AddNodeChildCommandRaw): AddNodeChildCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AddNodeChildCommand
        ? (new Class(raw) as AddNodeChildCommand)
        : new AddNodeChildCommand(raw);
    }
    if (wrapper instanceof AddNodeChildCommand) return wrapper;
    throw new TypeError('Cannot create AddNodeChildCommand: the entity already has a different wrapper');
  }

  get child(): Node {
    const raw = this.raw.child;
    return Node.from(raw);
  }

  get index(): number {
    return this.raw.index;
  }

  get parent(): Node {
    const raw = this.raw.parent;
    return Node.from(raw);
  }
}
