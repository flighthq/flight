import type { ChannelMixerAdjustment as ChannelMixerAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createChannelMixerAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ChannelMixerAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: ChannelMixerAdjustmentRaw;

  constructor(raw: ChannelMixerAdjustmentRaw = createChannelMixerAdjustment()) {
    super(raw);
  }

  static override from(raw: ChannelMixerAdjustmentRaw): ChannelMixerAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ChannelMixerAdjustment
        ? (new Class(raw) as ChannelMixerAdjustment)
        : new ChannelMixerAdjustment(raw);
    }
    if (wrapper instanceof ChannelMixerAdjustment) return wrapper;
    throw new TypeError('Cannot create ChannelMixerAdjustment: the entity already has a different wrapper');
  }

  override get kind(): 'ChannelMixerAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'ChannelMixerAdjustment') {
    this.raw.kind = value;
  }

  get matrix(): readonly number[] {
    return this.raw.matrix;
  }

  set matrix(value: readonly number[]) {
    this.raw.matrix = value;
  }
}
