import type {
  DragonBonesRegistry as DragonBonesRegistryRaw,
  DragonBonesSectionHandler,
  DragonBonesSectionHandlerEntry,
  DragonBonesSectionKind,
  DragonBonesTimelineHandler,
  DragonBonesTimelineHandlerEntry,
  DragonBonesTimelineKind,
} from '@flighthq/skeleton2d-formats/contract';
import {
  createDragonBonesRegistry,
  registerAllDragonBonesHandlers,
  registerDragonBonesSectionHandler,
  registerDragonBonesSectionHandlers,
  registerDragonBonesTimelineHandler,
  registerDragonBonesTimelineHandlers,
} from '@flighthq/skeleton2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class DragonBonesRegistry extends Entity {
  declare readonly raw: DragonBonesRegistryRaw;

  constructor(raw: DragonBonesRegistryRaw = createDragonBonesRegistry()) {
    super(raw);
  }

  static create(): DragonBonesRegistry {
    return new DragonBonesRegistry(createDragonBonesRegistry());
  }

  static override from(raw: DragonBonesRegistryRaw): DragonBonesRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DragonBonesRegistry(raw);
    if (wrapper instanceof DragonBonesRegistry) return wrapper;
    throw new TypeError('Cannot create DragonBonesRegistry: the entity already has a different wrapper');
  }

  get sectionHandlers(): DragonBonesSectionHandlerEntry[] {
    return this.raw.sectionHandlers;
  }

  set sectionHandlers(value: DragonBonesSectionHandlerEntry[]) {
    this.raw.sectionHandlers = value;
  }

  get timelineHandlers(): DragonBonesTimelineHandlerEntry[] {
    return this.raw.timelineHandlers;
  }

  set timelineHandlers(value: DragonBonesTimelineHandlerEntry[]) {
    this.raw.timelineHandlers = value;
  }

  registerAllHandlers(): void {
    registerAllDragonBonesHandlers(this.raw);
  }

  registerSectionHandler(kind: DragonBonesSectionKind, handle: DragonBonesSectionHandler): void {
    registerDragonBonesSectionHandler(this.raw, kind, handle);
  }

  registerSectionHandlers(): void {
    registerDragonBonesSectionHandlers(this.raw);
  }

  registerTimelineHandler(kind: DragonBonesTimelineKind, handle: DragonBonesTimelineHandler): void {
    registerDragonBonesTimelineHandler(this.raw, kind, handle);
  }

  registerTimelineHandlers(): void {
    registerDragonBonesTimelineHandlers(this.raw);
  }
}
