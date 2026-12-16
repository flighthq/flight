import type { ReorderNodeChildCommand as ReorderNodeChildCommandRaw } from '@flighthq/command/contract';
import { ReorderNodeChildCommandKind, createReorderNodeChildCommand } from '@flighthq/command/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Command } from './command.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node } from './node.ts';

export class ReorderNodeChildCommand extends Command {
  static {
    registerEntityClass(ReorderNodeChildCommandKind, ReorderNodeChildCommand);
  }

  declare readonly raw: ReorderNodeChildCommandRaw;

  constructor(raw: ReorderNodeChildCommandRaw) {
    super(raw);
  }

  static create(
    label: string,
    parent: Node | NodeAny,
    child: Node | NodeAny,
    toIndex: number,
  ): ReorderNodeChildCommand {
    return new ReorderNodeChildCommand(
      createReorderNodeChildCommand(
        label,
        parent instanceof Entity ? parent.raw : parent,
        child instanceof Entity ? child.raw : child,
        toIndex,
      ),
    );
  }

  static override from(raw: ReorderNodeChildCommandRaw): ReorderNodeChildCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ReorderNodeChildCommand
        ? (new Class(raw) as ReorderNodeChildCommand)
        : new ReorderNodeChildCommand(raw);
    }
    if (wrapper instanceof ReorderNodeChildCommand) return wrapper;
    throw new TypeError('Cannot create ReorderNodeChildCommand: the entity already has a different wrapper');
  }

  get child(): Node {
    const raw = this.raw.child;
    return Node.from(raw);
  }

  get fromIndex(): number {
    return this.raw.fromIndex;
  }

  get parent(): Node {
    const raw = this.raw.parent;
    return Node.from(raw);
  }

  get toIndex(): number {
    return this.raw.toIndex;
  }
}
