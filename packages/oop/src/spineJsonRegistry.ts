import type {
  SpineJsonRegistry as SpineJsonRegistryRaw,
  SpineJsonSectionHandler,
  SpineJsonSectionHandlerEntry,
  SpineJsonSectionKind,
  SpineJsonTimelineHandler,
  SpineJsonTimelineHandlerEntry,
  SpineJsonTimelineKind,
} from '@flighthq/skeleton2d-formats/contract';
import {
  createSpineJsonRegistry,
  registerAllSpineJsonHandlers,
  registerSpineJsonSectionHandler,
  registerSpineJsonSectionHandlers,
  registerSpineJsonTimelineHandler,
  registerSpineJsonTimelineHandlers,
} from '@flighthq/skeleton2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpineJsonRegistry extends Entity {
  declare readonly raw: SpineJsonRegistryRaw;

  constructor(raw: SpineJsonRegistryRaw = createSpineJsonRegistry()) {
    super(raw);
  }

  static create(): SpineJsonRegistry {
    return new SpineJsonRegistry(createSpineJsonRegistry());
  }

  static override from(raw: SpineJsonRegistryRaw): SpineJsonRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpineJsonRegistry(raw);
    if (wrapper instanceof SpineJsonRegistry) return wrapper;
    throw new TypeError('Cannot create SpineJsonRegistry: the entity already has a different wrapper');
  }

  get sectionHandlers(): SpineJsonSectionHandlerEntry[] {
    return this.raw.sectionHandlers;
  }

  set sectionHandlers(value: SpineJsonSectionHandlerEntry[]) {
    this.raw.sectionHandlers = value;
  }

  get timelineHandlers(): SpineJsonTimelineHandlerEntry[] {
    return this.raw.timelineHandlers;
  }

  set timelineHandlers(value: SpineJsonTimelineHandlerEntry[]) {
    this.raw.timelineHandlers = value;
  }

  registerAllHandlers(): void {
    registerAllSpineJsonHandlers(this.raw);
  }

  registerSectionHandler(kind: SpineJsonSectionKind, handle: SpineJsonSectionHandler): void {
    registerSpineJsonSectionHandler(this.raw, kind, handle);
  }

  registerSectionHandlers(): void {
    registerSpineJsonSectionHandlers(this.raw);
  }

  registerTimelineHandler(kind: SpineJsonTimelineKind, handle: SpineJsonTimelineHandler): void {
    registerSpineJsonTimelineHandler(this.raw, kind, handle);
  }

  registerTimelineHandlers(): void {
    registerSpineJsonTimelineHandlers(this.raw);
  }
}
