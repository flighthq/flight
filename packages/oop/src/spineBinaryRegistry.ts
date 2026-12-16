import type {
  SpineBinaryRegistry as SpineBinaryRegistryRaw,
  SpineBinarySectionHandler,
  SpineBinarySectionHandlerEntry,
  SpineBinarySectionKind,
  SpineBinaryTimelineHandler,
  SpineBinaryTimelineHandlerEntry,
  SpineBinaryTimelineKind,
} from '@flighthq/skeleton2d-formats/contract';
import {
  createSpineBinaryRegistry,
  registerAllSpineBinaryHandlers,
  registerSpineBinarySectionHandler,
  registerSpineBinarySectionHandlers,
  registerSpineBinaryTimelineHandler,
  registerSpineBinaryTimelineHandlers,
} from '@flighthq/skeleton2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpineBinaryRegistry extends Entity {
  declare readonly raw: SpineBinaryRegistryRaw;

  constructor(raw: SpineBinaryRegistryRaw = createSpineBinaryRegistry()) {
    super(raw);
  }

  static create(): SpineBinaryRegistry {
    return new SpineBinaryRegistry(createSpineBinaryRegistry());
  }

  static override from(raw: SpineBinaryRegistryRaw): SpineBinaryRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpineBinaryRegistry(raw);
    if (wrapper instanceof SpineBinaryRegistry) return wrapper;
    throw new TypeError('Cannot create SpineBinaryRegistry: the entity already has a different wrapper');
  }

  get sectionHandlers(): SpineBinarySectionHandlerEntry[] {
    return this.raw.sectionHandlers;
  }

  set sectionHandlers(value: SpineBinarySectionHandlerEntry[]) {
    this.raw.sectionHandlers = value;
  }

  get timelineHandlers(): SpineBinaryTimelineHandlerEntry[] {
    return this.raw.timelineHandlers;
  }

  set timelineHandlers(value: SpineBinaryTimelineHandlerEntry[]) {
    this.raw.timelineHandlers = value;
  }

  /** Registers every built-in Spine binary section and timeline handler. */
  registerAllHandlers(): void {
    registerAllSpineBinaryHandlers(this.raw);
  }

  registerSectionHandler(kind: SpineBinarySectionKind, handle: SpineBinarySectionHandler): void {
    registerSpineBinarySectionHandler(this.raw, kind, handle);
  }

  registerSectionHandlers(): void {
    registerSpineBinarySectionHandlers(this.raw);
  }

  registerTimelineHandler(kind: SpineBinaryTimelineKind, handle: SpineBinaryTimelineHandler): void {
    registerSpineBinaryTimelineHandler(this.raw, kind, handle);
  }

  registerTimelineHandlers(): void {
    registerSpineBinaryTimelineHandlers(this.raw);
  }
}
