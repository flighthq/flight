import type { Command as CommandRaw, CompositeCommand as CompositeCommandRaw } from '@flighthq/command/contract';
import { CompositeCommandKind, createCompositeCommand } from '@flighthq/command/contract';

import { Command } from './command.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';

export class CompositeCommand extends Command {
  static {
    registerEntityClass(CompositeCommandKind, CompositeCommand);
  }

  declare readonly raw: CompositeCommandRaw;

  constructor(raw: CompositeCommandRaw) {
    super(raw);
  }

  /** Applies `children` as one history entry, in order; undo runs them in reverse. Nesting is allowed. */
  static create(label: string, children: readonly CommandRaw[]): CompositeCommand {
    return new CompositeCommand(createCompositeCommand(label, children));
  }

  static override from(raw: CompositeCommandRaw): CompositeCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CompositeCommand
        ? (new Class(raw) as CompositeCommand)
        : new CompositeCommand(raw);
    }
    if (wrapper instanceof CompositeCommand) return wrapper;
    throw new TypeError('Cannot create CompositeCommand: the entity already has a different wrapper');
  }

  get children(): readonly CommandRaw[] {
    return this.raw.children;
  }
}
