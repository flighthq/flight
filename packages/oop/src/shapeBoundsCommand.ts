import type { ShapeBoundsCommand as ShapeBoundsCommandRaw, ShapeBoundsCommandHandler } from '@flighthq/shape/contract';
import { getShapeBoundsCommand, registerShapeBoundsCommand } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ShapeBoundsCommand extends Entity {
  declare readonly raw: ShapeBoundsCommandRaw<any>;

  constructor(raw: ShapeBoundsCommandRaw<any>) {
    super(raw);
  }

  static override from(raw: ShapeBoundsCommandRaw<any>): ShapeBoundsCommand {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ShapeBoundsCommand(raw);
    if (wrapper instanceof ShapeBoundsCommand) return wrapper;
    throw new TypeError('Cannot create ShapeBoundsCommand: the entity already has a different wrapper');
  }

  static get(key: string): Readonly<ShapeBoundsCommand> | null {
    const raw = getShapeBoundsCommand(key);
    return raw === null || raw === undefined ? raw : ShapeBoundsCommand.from(raw);
  }

  get fillBounds(): ShapeBoundsCommandHandler | null {
    return this.raw.fillBounds;
  }

  get key(): ShapeBoundsCommandRaw<any>['key'] {
    return this.raw.key;
  }

  get strokeBounds(): ShapeBoundsCommandHandler | null {
    return this.raw.strokeBounds;
  }

  register(): void {
    registerShapeBoundsCommand(this.raw);
  }
}
