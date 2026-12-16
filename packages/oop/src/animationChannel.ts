import type {
  AnimationChannel as AnimationChannelRaw,
  AnimationTrack as AnimationTrackRaw,
} from '@flighthq/animation/contract';
import { createAnimationChannel } from '@flighthq/animation/contract';

import { AnimationTrack } from './animationTrack.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationChannel extends Entity {
  declare readonly raw: AnimationChannelRaw;

  constructor(raw: AnimationChannelRaw) {
    super(raw);
  }

  static create(track: AnimationTrack | AnimationTrackRaw, targetRef: unknown): AnimationChannel {
    return new AnimationChannel(createAnimationChannel(track instanceof Entity ? track.raw : track, targetRef));
  }

  static override from(raw: AnimationChannelRaw): AnimationChannel {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationChannel(raw);
    if (wrapper instanceof AnimationChannel) return wrapper;
    throw new TypeError('Cannot create AnimationChannel: the entity already has a different wrapper');
  }

  get targetRef(): unknown {
    return this.raw.targetRef;
  }

  set targetRef(value: unknown) {
    this.raw.targetRef = value;
  }

  get track(): AnimationTrack {
    const raw = this.raw.track;
    return AnimationTrack.from(raw);
  }

  set track(value: AnimationTrack | AnimationTrackRaw) {
    this.raw.track = value instanceof Entity ? value.raw : value;
  }
}
