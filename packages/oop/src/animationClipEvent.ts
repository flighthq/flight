import type { AnimationClipEvent as AnimationClipEventRaw } from '@flighthq/animation/contract';
import { createAnimationClipEvent } from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationClipEvent extends Entity {
  declare readonly raw: AnimationClipEventRaw;

  constructor(raw: AnimationClipEventRaw) {
    super(raw);
  }

  static create(time: number, name: string, payload?: unknown): AnimationClipEvent {
    return new AnimationClipEvent(createAnimationClipEvent(time, name, payload));
  }

  static override from(raw: AnimationClipEventRaw): AnimationClipEvent {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationClipEvent(raw);
    if (wrapper instanceof AnimationClipEvent) return wrapper;
    throw new TypeError('Cannot create AnimationClipEvent: the entity already has a different wrapper');
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  get payload(): unknown {
    return this.raw.payload;
  }

  set payload(value: unknown) {
    this.raw.payload = value;
  }

  get time(): number {
    return this.raw.time;
  }

  set time(value: number) {
    this.raw.time = value;
  }
}
