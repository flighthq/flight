import type {
  MidiAccess as MidiAccessRaw,
  MidiAccessDisposeOutcome,
  MidiAccessPortsOutcome,
  MidiInputPort,
  MidiOutputPort,
} from '@flighthq/midi/contract';
import { disposeMidiAccess, getMidiAccessInputPorts, getMidiAccessOutputPorts } from '@flighthq/midi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MidiAccess extends Entity {
  declare readonly raw: MidiAccessRaw;

  constructor(raw: MidiAccessRaw) {
    super(raw);
  }

  static override from(raw: MidiAccessRaw): MidiAccess {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MidiAccess(raw);
    if (wrapper instanceof MidiAccess) return wrapper;
    throw new TypeError('Cannot create MidiAccess: the entity already has a different wrapper');
  }

  get inputPorts(): MidiAccessPortsOutcome<MidiInputPort> {
    return getMidiAccessInputPorts(this.raw);
  }

  get outputPorts(): MidiAccessPortsOutcome<MidiOutputPort> {
    return getMidiAccessOutputPorts(this.raw);
  }

  dispose(): Promise<MidiAccessDisposeOutcome> {
    return disposeMidiAccess(this.raw);
  }
}
