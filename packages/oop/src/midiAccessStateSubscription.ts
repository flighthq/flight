import type {
  MidiAccess as MidiAccessRaw,
  MidiAccessStateSubscription as MidiAccessStateSubscriptionRaw,
  MidiPort,
  MidiSubscriptionAttachOutcome,
  MidiSubscriptionDetachOutcome,
  MidiSubscriptionDisposeOutcome,
} from '@flighthq/midi/contract';
import {
  attachMidiAccessStateSubscription,
  createMidiAccessStateSubscription,
  detachMidiAccessStateSubscription,
  disposeMidiAccessStateSubscription,
} from '@flighthq/midi/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { MidiAccess } from './midiAccess.ts';

export class MidiAccessStateSubscription extends Entity {
  declare readonly raw: MidiAccessStateSubscriptionRaw;

  constructor(raw: MidiAccessStateSubscriptionRaw = createMidiAccessStateSubscription()) {
    super(raw);
  }

  static create(): MidiAccessStateSubscription {
    return new MidiAccessStateSubscription(createMidiAccessStateSubscription());
  }

  static override from(raw: MidiAccessStateSubscriptionRaw): MidiAccessStateSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MidiAccessStateSubscription(raw);
    if (wrapper instanceof MidiAccessStateSubscription) return wrapper;
    throw new TypeError('Cannot create MidiAccessStateSubscription: the entity already has a different wrapper');
  }

  get onMidiAccessStateChange(): Signal<Readonly<MidiPort>> {
    return this.raw.onMidiAccessStateChange;
  }

  attach(access: MidiAccess | MidiAccessRaw): Promise<MidiSubscriptionAttachOutcome> {
    return attachMidiAccessStateSubscription(access instanceof Entity ? access.raw : access, this.raw);
  }

  detach(): Promise<MidiSubscriptionDetachOutcome> {
    return detachMidiAccessStateSubscription(this.raw);
  }

  dispose(): Promise<MidiSubscriptionDisposeOutcome> {
    return disposeMidiAccessStateSubscription(this.raw);
  }
}
