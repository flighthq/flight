import type {
  SvgClipHandlerEntry,
  SvgElementHandlerEntry,
  SvgRegistry as SvgRegistryRaw,
} from '@flighthq/scene2d-formats/contract';
import { createSvgRegistry } from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SvgRegistry extends Entity {
  declare readonly raw: SvgRegistryRaw;

  constructor(raw: SvgRegistryRaw = createSvgRegistry()) {
    super(raw);
  }

  static create(): SvgRegistry {
    return new SvgRegistry(createSvgRegistry());
  }

  static override from(raw: SvgRegistryRaw): SvgRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SvgRegistry(raw);
    if (wrapper instanceof SvgRegistry) return wrapper;
    throw new TypeError('Cannot create SvgRegistry: the entity already has a different wrapper');
  }

  get clipHandlers(): SvgClipHandlerEntry[] {
    return this.raw.clipHandlers;
  }

  set clipHandlers(value: SvgClipHandlerEntry[]) {
    this.raw.clipHandlers = value;
  }

  get elementHandlers(): SvgElementHandlerEntry[] {
    return this.raw.elementHandlers;
  }

  set elementHandlers(value: SvgElementHandlerEntry[]) {
    this.raw.elementHandlers = value;
  }
}
