import type { RemoveNodeChildCommand as RemoveNodeChildCommandRaw } from '@flighthq/command/contract';
import { RemoveNodeChildCommandKind, createRemoveNodeChildCommand } from '@flighthq/command/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Command } from './command.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node } from './node.ts';

export class RemoveNodeChildCommand extends Command {
  static {
    registerEntityClass(RemoveNodeChildCommandKind, RemoveNodeChildCommand);
  }

  declare readonly raw: RemoveNodeChildCommandRaw;

  constructor(raw: RemoveNodeChildCommandRaw) {
    super(raw);
  }

  static create(label: string, parent: Node | NodeAny, child: Node | NodeAny): RemoveNodeChildCommand {
    return new RemoveNodeChildCommand(
      createRemoveNodeChildCommand(
        label,
        parent instanceof Entity ? parent.raw : parent,
        child instanceof Entity ? child.raw : child,
      ),
    );
  }

  static override from(raw: RemoveNodeChildCommandRaw): RemoveNodeChildCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RemoveNodeChildCommand
        ? (new Class(raw) as RemoveNodeChildCommand)
        : new RemoveNodeChildCommand(raw);
    }
    if (wrapper instanceof RemoveNodeChildCommand) return wrapper;
    throw new TypeError('Cannot create RemoveNodeChildCommand: the entity already has a different wrapper');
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
