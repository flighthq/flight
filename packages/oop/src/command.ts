import type {
  Command as CommandRaw,
  CommandDispatchExplanation,
  CommandHistory as CommandHistoryRaw,
} from '@flighthq/command/contract';
import { executeCommand, explainCommandDispatch } from '@flighthq/command/contract';
import type { Kind } from '@flighthq/entity/contract';

import type { CommandHistory } from './commandHistory.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Command extends Entity {
  declare readonly raw: CommandRaw;

  constructor(raw: CommandRaw) {
    super(raw);
  }

  static override from(raw: CommandRaw): Command {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Command ? (new Class(raw) as Command) : new Command(raw);
    }
    if (wrapper instanceof Command) return wrapper;
    throw new TypeError('Cannot create Command: the entity already has a different wrapper');
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  get label(): string {
    return this.raw.label;
  }

  execute(history: CommandHistory | CommandHistoryRaw): boolean {
    return executeCommand(history instanceof Entity ? history.raw : history, this.raw);
  }

  explainDispatch(history: CommandHistory | Readonly<CommandHistoryRaw>): CommandDispatchExplanation {
    return explainCommandDispatch(history instanceof Entity ? history.raw : history, this.raw);
  }
}
