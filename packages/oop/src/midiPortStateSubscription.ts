import type {
  MidiPort,
  MidiPortStateSubscription as MidiPortStateSubscriptionRaw,
  MidiSubscriptionAttachOutcome,
  MidiSubscriptionDetachOutcome,
  MidiSubscriptionDisposeOutcome,
} from '@flighthq/midi/contract';
import {
  attachMidiPortStateSubscription,
  createMidiPortStateSubscription,
  detachMidiPortStateSubscription,
  disposeMidiPortStateSubscription,
} from '@flighthq/midi/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MidiPortStateSubscription extends Entity {
  declare readonly raw: MidiPortStateSubscriptionRaw;

  constructor(raw: MidiPortStateSubscriptionRaw = createMidiPortStateSubscription()) {
    super(raw);
  }

  static create(): MidiPortStateSubscription {
    return new MidiPortStateSubscription(createMidiPortStateSubscription());
  }

  static override from(raw: MidiPortStateSubscriptionRaw): MidiPortStateSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MidiPortStateSubscription(raw);
    if (wrapper instanceof MidiPortStateSubscription) return wrapper;
    throw new TypeError('Cannot create MidiPortStateSubscription: the entity already has a different wrapper');
  }

  get onMidiPortStateChange(): Signal<Readonly<MidiPort>> {
    return this.raw.onMidiPortStateChange;
  }

  attach(port: MidiPort): Promise<MidiSubscriptionAttachOutcome> {
    return attachMidiPortStateSubscription(port, this.raw);
  }

  detach(): Promise<MidiSubscriptionDetachOutcome> {
    return detachMidiPortStateSubscription(this.raw);
  }

  dispose(): Promise<MidiSubscriptionDisposeOutcome> {
    return disposeMidiPortStateSubscription(this.raw);
  }
}
