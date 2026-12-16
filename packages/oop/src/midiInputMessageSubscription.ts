import type {
  MidiInputMessage,
  MidiInputMessageSubscription as MidiInputMessageSubscriptionRaw,
  MidiInputPort,
  MidiSubscriptionAttachOutcome,
  MidiSubscriptionDetachOutcome,
  MidiSubscriptionDisposeOutcome,
} from '@flighthq/midi/contract';
import {
  attachMidiInputMessageSubscription,
  createMidiInputMessageSubscription,
  detachMidiInputMessageSubscription,
  disposeMidiInputMessageSubscription,
} from '@flighthq/midi/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MidiInputMessageSubscription extends Entity {
  declare readonly raw: MidiInputMessageSubscriptionRaw;

  constructor(raw: MidiInputMessageSubscriptionRaw = createMidiInputMessageSubscription()) {
    super(raw);
  }

  static create(): MidiInputMessageSubscription {
    return new MidiInputMessageSubscription(createMidiInputMessageSubscription());
  }

  static override from(raw: MidiInputMessageSubscriptionRaw): MidiInputMessageSubscription {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MidiInputMessageSubscription(raw);
    if (wrapper instanceof MidiInputMessageSubscription) return wrapper;
    throw new TypeError('Cannot create MidiInputMessageSubscription: the entity already has a different wrapper');
  }

  get onMidiInputMessage(): Signal<Readonly<MidiInputMessage>> {
    return this.raw.onMidiInputMessage;
  }

  attach(input: MidiInputPort): Promise<MidiSubscriptionAttachOutcome> {
    return attachMidiInputMessageSubscription(input, this.raw);
  }

  detach(): Promise<MidiSubscriptionDetachOutcome> {
    return detachMidiInputMessageSubscription(this.raw);
  }

  dispose(): Promise<MidiSubscriptionDisposeOutcome> {
    return disposeMidiInputMessageSubscription(this.raw);
  }
}
