import type { InputTargetHandle as InputTargetHandleRaw } from '@flighthq/input/contract';
import { createInputTargetHandle } from '@flighthq/input/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class InputTargetHandle extends Entity {
  declare readonly raw: InputTargetHandleRaw;

  constructor(raw: InputTargetHandleRaw = createInputTargetHandle()) {
    super(raw);
  }

  /**
   * Allocates an input target handle for a host adapter (TS `InputTargetHandle` is an Entity but the
   * pinned TS package exports no factory).
   */
  static create(): InputTargetHandle {
    return new InputTargetHandle(createInputTargetHandle());
  }

  static override from(raw: InputTargetHandleRaw): InputTargetHandle {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new InputTargetHandle(raw);
    if (wrapper instanceof InputTargetHandle) return wrapper;
    throw new TypeError('Cannot create InputTargetHandle: the entity already has a different wrapper');
  }
}
