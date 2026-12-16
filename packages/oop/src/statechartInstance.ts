import type { LogState as LogStateRaw } from '@flighthq/log/contract';
import type {
  Statechart as StatechartRaw,
  StatechartDurationGuard,
  StatechartInstance as StatechartInstanceRaw,
  StatechartSignals,
  StatechartTransitionExplanation,
} from '@flighthq/statechart/contract';
import {
  advanceStatechartInstance,
  areStatechartGuardsEnabled,
  createStatechartInstance,
  disableStatechartGuards,
  enableStatechartGuards,
  enableStatechartSignals,
  explainStatechartTransition,
  fireStatechartTrigger,
  getStatechartRegionBlend,
  getStatechartRegionState,
  getStatechartSignals,
  setStatechartBooleanInput,
  setStatechartNumberInput,
  setStatechartRegionDuration,
} from '@flighthq/statechart/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';
import { Statechart } from './statechart.ts';

export class StatechartInstance extends Entity {
  declare readonly raw: StatechartInstanceRaw;

  constructor(raw: StatechartInstanceRaw) {
    super(raw);
  }

  static create(chart: Statechart | StatechartRaw): StatechartInstance {
    return new StatechartInstance(createStatechartInstance(chart instanceof Entity ? chart.raw : chart));
  }

  static override from(raw: StatechartInstanceRaw): StatechartInstance {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new StatechartInstance(raw);
    if (wrapper instanceof StatechartInstance) return wrapper;
    throw new TypeError('Cannot create StatechartInstance: the entity already has a different wrapper');
  }

  get chart(): Statechart {
    const raw = this.raw.chart;
    return Statechart.from(raw);
  }

  get durationGuard(): StatechartDurationGuard | null {
    return this.raw.durationGuard;
  }

  set durationGuard(value: StatechartDurationGuard | null) {
    this.raw.durationGuard = value;
  }

  get inputValues(): Float64Array {
    return this.raw.inputValues;
  }

  get regionBlend(): Float32Array {
    return this.raw.regionBlend;
  }

  get regionDuration(): Float64Array {
    return this.raw.regionDuration;
  }

  get regionElapsed(): Float64Array {
    return this.raw.regionElapsed;
  }

  get regionStates(): Int32Array {
    return this.raw.regionStates;
  }

  get regionTransitions(): Int32Array {
    return this.raw.regionTransitions;
  }

  get signals(): StatechartSignals | null {
    return this.raw.signals;
  }

  set signals(value: StatechartSignals | null) {
    this.raw.signals = value;
  }

  advance(deltaTime: number): number {
    return advanceStatechartInstance(this.raw, deltaTime);
  }

  areGuardsEnabled(): boolean {
    return areStatechartGuardsEnabled(this.raw);
  }

  disableGuards(): void {
    disableStatechartGuards(this.raw);
  }

  enableGuards(logState: LogState | LogStateRaw, clock: () => number): void {
    enableStatechartGuards(this.raw, logState instanceof Entity ? logState.raw : logState, clock);
  }

  enableSignals(): StatechartSignals {
    return enableStatechartSignals(this.raw);
  }

  explainTransition(regionIndex: number): StatechartTransitionExplanation {
    return explainStatechartTransition(this.raw, regionIndex);
  }

  fireTrigger(inputIndex: number): void {
    fireStatechartTrigger(this.raw, inputIndex);
  }

  getRegionBlend(regionIndex: number): number {
    return getStatechartRegionBlend(this.raw, regionIndex);
  }

  getRegionState(regionIndex: number): number {
    return getStatechartRegionState(this.raw, regionIndex);
  }

  getSignals(): StatechartSignals | null {
    return getStatechartSignals(this.raw);
  }

  setBooleanInput(inputIndex: number, value: boolean): void {
    setStatechartBooleanInput(this.raw, inputIndex, value);
  }

  setNumberInput(inputIndex: number, value: number): void {
    setStatechartNumberInput(this.raw, inputIndex, value);
  }

  setRegionDuration(regionIndex: number, duration: number): void {
    setStatechartRegionDuration(this.raw, regionIndex, duration);
  }
}
