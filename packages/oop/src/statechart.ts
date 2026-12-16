import type { Statechart as StatechartRaw, StatechartInput, StatechartRegion } from '@flighthq/statechart/contract';
import { getStatechartInputIndex } from '@flighthq/statechart/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Statechart extends Entity {
  declare readonly raw: StatechartRaw;

  constructor(raw: StatechartRaw) {
    super(raw);
  }

  static override from(raw: StatechartRaw): Statechart {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Statechart(raw);
    if (wrapper instanceof Statechart) return wrapper;
    throw new TypeError('Cannot create Statechart: the entity already has a different wrapper');
  }

  get inputs(): readonly Readonly<StatechartInput>[] {
    return this.raw.inputs;
  }

  set inputs(value: readonly Readonly<StatechartInput>[]) {
    this.raw.inputs = value;
  }

  get name(): string | undefined {
    return this.raw.name;
  }

  set name(value: string | undefined) {
    this.raw.name = value;
  }

  get regions(): readonly Readonly<StatechartRegion>[] {
    return this.raw.regions;
  }

  set regions(value: readonly Readonly<StatechartRegion>[]) {
    this.raw.regions = value;
  }

  getInputIndex(name: string): number {
    return getStatechartInputIndex(this.raw, name);
  }
}
