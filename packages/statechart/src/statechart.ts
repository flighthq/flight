// Generated from crates/flight-statechart/src/statechart.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';

import { initializeStatechartInstanceFields } from './statechartInstanceFields.ts';
import {
  isStatechartComparison,
  isStatechartInteger,
  isStatechartString,
  throwStatechartInputKindTypeError,
  throwStatechartTypeError,
  throwStatechartUnknownInputKindTypeError,
} from './statechartRuntime.ts';
import { emitStatechartStateChange } from './statechartSignalEmit.ts';
import {
  createStatechartFloat32Array,
  createStatechartFloat64Array,
  createStatechartInt32Array,
} from './statechartTypedArrays.ts';
import type { StatechartComparison, StatechartInputKind, StatechartTransitionStatus } from './types.ts';
import type {
  Statechart,
  StatechartCondition,
  StatechartInput,
  StatechartInstance,
  StatechartRegion,
  StatechartState,
  StatechartTransition,
  StatechartTransitionExplanation,
} from './types.ts';

export function advanceStatechartInstance(instance: StatechartInstance, deltaTime: number): number {
  const deltaTimeMs = Number.isFinite(deltaTime) && deltaTime > 0 ? deltaTime : 0;
  const chart = instance.chart;
  const regionCount = chart.regions.length;
  let changed: number[] | null = null;
  let changedCount = 0;
  for (let regionIndex = 0; regionIndex < regionCount; regionIndex++) {
    const previousStateIndex = instance.regionStates[regionIndex];
    if (advanceStatechartRegion(instance, chart, regionIndex | 0, deltaTimeMs)) {
      changedCount++;
      if (instance.signals !== null) {
        if (changed === null) {
          changed = [] as never[];
        }
        const activeChanged = changed!;
        activeChanged.push(regionIndex | 0);
        activeChanged.push(previousStateIndex);
      }
    }
  }
  clearStatechartTriggers(instance, chart);
  const signals = instance.signals;
  if (signals !== null) {
    const activeSignals = signals;
    if (changed !== null) {
      const activeChanged = changed;
      let changedIndex = 0;
      while (changedIndex < activeChanged.length) {
        const regionIndex = activeChanged[changedIndex];
        const previousStateIndex = activeChanged[changedIndex + 1];
        const newStateIndex = instance.regionStates[regionIndex >>> 0];
        emitStatechartStateChange(activeSignals, regionIndex, previousStateIndex, newStateIndex);
        changedIndex += 2;
      }
    }
  }
  return changedCount;
}

/**
 * Creates a validated shared chart from its inputs and regions, copied in order (TS: the
 * `Statechart` object literal). An index outside its list or an invalid duration throws as
 * instance creation does, so an invalid chart never exists.
 */
export function createStatechart(
  inputs: Readonly<StatechartInput[]>,
  regions: Readonly<StatechartRegion[]>,
): Statechart {
  const chart: Statechart = { inputs: [...inputs], name: undefined, regions: [...regions] };
  validateStatechart(chart);
  return chart;
}

/**
 * Creates one transition condition (TS: the `StatechartCondition` object literal).
 */
export function createStatechartCondition(
  inputIndex: number,
  comparison: StatechartComparison,
  value: number,
): StatechartCondition {
  return { comparison, inputIndex, value };
}

/**
 * Creates one unnamed input (TS: the `StatechartInput` object literal).
 */
export function createStatechartInput(kind: StatechartInputKind, initialValue: number): StatechartInput {
  return { initialValue, kind, name: undefined };
}

export function createStatechartInstance(chart: Statechart): StatechartInstance {
  let out: StatechartInstance = allocateEntity<StatechartInstance>();
  initializeStatechartInstancePortable(out, chart);
  return out;
}

/**
 * Creates one unnamed region from its states, copied in order (TS: the `StatechartRegion` object
 * literal).
 */
export function createStatechartRegion(
  initialStateIndex: number,
  states: Readonly<StatechartState[]>,
): StatechartRegion {
  return { initialStateIndex, name: undefined, states: [...states] };
}

/**
 * Creates one unnamed state of `kind` from its transitions, copied in order (TS: the
 * `StatechartState` object literal).
 */
export function createStatechartState(kind: string, transitions: Readonly<StatechartTransition[]>): StatechartState {
  return { kind, name: undefined, transitions: [...transitions] };
}

/**
 * Creates one transition from its conditions, copied in order (TS: the `StatechartTransition`
 * object literal).
 */
export function createStatechartTransition(
  targetStateIndex: number,
  durationMs: number,
  exitTimeRatio: number,
  conditions: Readonly<StatechartCondition[]>,
): StatechartTransition {
  return { conditions: [...conditions], durationMs, exitTimeRatio, targetStateIndex };
}

export function explainStatechartTransition(
  instance: StatechartInstance,
  regionIndex: number,
): StatechartTransitionExplanation {
  if (!isStatechartInteger(regionIndex) || regionIndex < 0) {
    return invalidRegionExplanation(regionIndex);
  }
  const ri = regionIndex >>> 0;
  let chart = instance.chart;
  if (ri >= chart.regions.length) {
    return invalidRegionExplanation(regionIndex);
  }
  const region = chart.regions[ri];
  const sourceStateIndex = instance.regionStates[ri];
  if (sourceStateIndex < 0 || sourceStateIndex >>> 0 >= region.states.length) {
    return invalidRegionExplanation(regionIndex);
  }
  const state = region.states[sourceStateIndex >>> 0];
  const activeTransitionIndex = instance.regionTransitions[ri];
  if (activeTransitionIndex >= 0) {
    if (activeTransitionIndex >>> 0 >= state.transitions.length) {
      return invalidRegionExplanation(regionIndex);
    }
    const active = state.transitions[activeTransitionIndex >>> 0];
    return {
      blend: instance.regionBlend[ri],
      conditionIndex: -1,
      regionIndex,
      sourceStateIndex,
      status: 'Transitioning',
      targetStateIndex: active.targetStateIndex,
      transitionIndex: activeTransitionIndex,
    };
  }
  if (state.transitions.length === 0) {
    return {
      blend: 0,
      conditionIndex: -1,
      regionIndex,
      sourceStateIndex,
      status: 'NoTransitions',
      targetStateIndex: -1,
      transitionIndex: -1,
    };
  }
  let firstBlocked: StatechartTransitionExplanation | null = null;
  for (let transitionIndex = 0; transitionIndex < state.transitions.length; transitionIndex++) {
    const transition = state.transitions[transitionIndex];
    const conditionIndex = getFirstUnmetCondition(instance, chart, transition);
    if (conditionIndex >= 0) {
      if (firstBlocked === null) {
        firstBlocked = {
          blend: 0,
          conditionIndex,
          regionIndex,
          sourceStateIndex,
          status: 'ConditionsUnmet',
          targetStateIndex: transition.targetStateIndex,
          transitionIndex: transitionIndex | 0,
        };
      }
      continue;
    }
    const exitStatus = getStatechartExitStatus(instance, ri, transition);
    if (exitStatus === 'MissingRegionDuration') {
      return {
        blend: 0,
        conditionIndex: -1,
        regionIndex,
        sourceStateIndex,
        status: 'MissingRegionDuration',
        targetStateIndex: transition.targetStateIndex,
        transitionIndex: transitionIndex | 0,
      };
    }
    if (exitStatus === 'ExitTimePending') {
      if (firstBlocked === null) {
        firstBlocked = {
          blend: 0,
          conditionIndex: -1,
          regionIndex,
          sourceStateIndex,
          status: 'ExitTimePending',
          targetStateIndex: transition.targetStateIndex,
          transitionIndex: transitionIndex | 0,
        };
      }
      continue;
    }
    return {
      blend: 0,
      conditionIndex: -1,
      regionIndex,
      sourceStateIndex,
      status: 'Ready',
      targetStateIndex: transition.targetStateIndex,
      transitionIndex: transitionIndex | 0,
    };
  }
  return firstBlocked!;
}

function advanceStatechartRegion(
  instance: StatechartInstance,
  chart: Statechart,
  regionIndex: number,
  deltaTimeMs: number,
): boolean {
  const ri = regionIndex >>> 0;
  const sourceStateIndex = instance.regionStates[ri];
  let transitionIndex = instance.regionTransitions[ri];
  const sourceTransitionCount = getStatechartTransitionCount(chart, regionIndex, sourceStateIndex);
  instance.regionElapsed[ri] += deltaTimeMs;
  if (transitionIndex >= 0) {
    if (transitionIndex >>> 0 >= sourceTransitionCount) {
      throw new RangeError(`Statechart region ${regionIndex} has an invalid active transition`);
    }
  } else {
    transitionIndex = getReadyTransitionIndex(instance, chart, regionIndex);
    if (transitionIndex < 0) {
      return false;
    }
    let current = instance;
    current.regionTransitions[ri] = transitionIndex;
    current.regionBlend[ri] = 0;
  }
  let durationMs = chart.regions[ri].states[sourceStateIndex >>> 0].transitions[transitionIndex >>> 0].durationMs;
  const target = chart.regions[ri].states[sourceStateIndex >>> 0].transitions[transitionIndex >>> 0].targetStateIndex;
  durationMs = Number.isFinite(durationMs) && durationMs > 0 ? durationMs : 0;
  const blend = durationMs === 0 ? 1 : Math.min(instance.regionBlend[ri] + deltaTimeMs / durationMs, 1);
  instance.regionBlend[ri] = blend;
  if (blend < 1) {
    return false;
  }
  let current = instance;
  current.regionStates[ri] = target;
  current.regionTransitions[ri] = -1;
  current.regionBlend[ri] = 0;
  current.regionDuration[ri] = 0;
  current.regionElapsed[ri] = 0;
  return true;
}

function assertStatechartInputKind(
  instance: StatechartInstance,
  inputIndex: number,
  expectedKind: StatechartInputKind,
): void {
  const chart = instance.chart;
  const inputCount = chart.inputs.length;
  if (!isStatechartInteger(inputIndex) || inputIndex < 0 || inputIndex >>> 0 >= inputCount) {
    throw new RangeError(`Statechart input index ${inputIndex} is out of range`);
  }
  const kind = chart.inputs[inputIndex >>> 0].kind;
  if (kind !== expectedKind) {
    throwStatechartInputKindTypeError(inputIndex, kind, expectedKind);
  }
}

function clearStatechartTriggers(instance: StatechartInstance, chart: Statechart): void {
  let current = instance;
  let inputIndex = 0;
  while (inputIndex < chart.inputs.length) {
    if (chart.inputs[inputIndex].kind === 'Trigger') {
      current.inputValues[inputIndex] = 0;
    }
    inputIndex++;
  }
}

function compareStatechartCondition(value: number, condition: Readonly<StatechartCondition>): boolean {
  switch (condition.comparison) {
    case 'Equal':
      return value === condition.value;
    case 'GreaterThan':
      return value > condition.value;
    case 'GreaterThanOrEqual':
      return value >= condition.value;
    case 'LessThan':
      return value < condition.value;
    case 'LessThanOrEqual':
      return value <= condition.value;
    case 'NotEqual':
      return value !== condition.value;
  }
}

export function fireStatechartTrigger(instance: StatechartInstance, inputIndex: number): void {
  assertStatechartInputKind(instance, inputIndex, 'Trigger');
  let current = instance;
  current.inputValues[inputIndex >>> 0] = 1;
}

export function getStatechartInputIndex(chart: Readonly<Statechart>, name: string): number {
  for (let inputIndex = 0; inputIndex < chart.inputs.length; inputIndex++) {
    if (chart.inputs[inputIndex].name === name) {
      return inputIndex | 0;
    }
  }
  return -1;
}

function getFirstUnmetCondition(
  instance: StatechartInstance,
  chart: Readonly<Statechart>,
  transition: Readonly<StatechartTransition>,
): number {
  for (let conditionIndex = 0; conditionIndex < transition.conditions.length; conditionIndex++) {
    const condition = transition.conditions[conditionIndex];
    if (condition.inputIndex < 0 || condition.inputIndex >>> 0 >= chart.inputs.length) {
      return conditionIndex | 0;
    }
    const input = chart.inputs[condition.inputIndex >>> 0];
    const inputValue = instance.inputValues[condition.inputIndex >>> 0];
    const met = input.kind === 'Trigger' ? inputValue !== 0 : compareStatechartCondition(inputValue, condition);
    if (!met) {
      return conditionIndex | 0;
    }
  }
  return -1;
}

function getReadyTransitionIndex(instance: StatechartInstance, chart: Statechart, regionIndex: number): number {
  const ri = regionIndex >>> 0;
  const sourceStateIndex = instance.regionStates[ri];
  const transitionCount = chart.regions[ri].states[sourceStateIndex >>> 0].transitions.length;
  for (let transitionIndex = 0; transitionIndex < transitionCount; transitionIndex++) {
    const transition = chart.regions[ri].states[sourceStateIndex >>> 0].transitions[transitionIndex];
    const unmet = getFirstUnmetCondition(instance, chart, transition);
    const exitStatus = getStatechartExitStatus(instance, ri, transition);
    const target = transition.targetStateIndex;
    if (unmet >= 0 || exitStatus === 'ExitTimePending') {
      continue;
    }
    if (exitStatus === 'MissingRegionDuration') {
      const explanation: StatechartTransitionExplanation = {
        blend: 0,
        conditionIndex: -1,
        regionIndex,
        sourceStateIndex,
        status: 'MissingRegionDuration',
        targetStateIndex: target,
        transitionIndex: transitionIndex | 0,
      } as const;
      const guard = instance.durationGuard;
      if (guard !== null) {
        const durationGuard = guard;
        durationGuard(instance, explanation);
      }
    }
    return transitionIndex | 0;
  }
  return -1;
}

function getStatechartExitStatus(
  instance: StatechartInstance,
  regionIndex: number,
  transition: Readonly<StatechartTransition>,
): StatechartTransitionStatus {
  if (transition.exitTimeRatio < 0) {
    return 'Ready';
  }
  const current = instance;
  const duration = current.regionDuration[regionIndex];
  if (duration <= 0) {
    return 'MissingRegionDuration';
  }
  return current.regionElapsed[regionIndex] / duration >= transition.exitTimeRatio ? 'Ready' : 'ExitTimePending';
}

export function getStatechartRegionBlend(instance: StatechartInstance, regionIndex: number): number {
  const current = instance;
  if (isStatechartInteger(regionIndex) && regionIndex >= 0 && regionIndex >>> 0 < current.regionBlend.length) {
    return current.regionBlend[regionIndex >>> 0];
  }
  return -1;
}

export function getStatechartRegionState(instance: StatechartInstance, regionIndex: number): number {
  const current = instance;
  if (isStatechartInteger(regionIndex) && regionIndex >= 0 && regionIndex >>> 0 < current.regionStates.length) {
    return current.regionStates[regionIndex >>> 0];
  }
  return -1;
}

export function initializeStatechartInstancePortable(
  out: EntityConstruction<StatechartInstance>,
  chart: Statechart,
): void {
  validateStatechart(chart);
  const chartInputCount = chart.inputs.length;
  const chartRegionCount = chart.regions.length;
  let inputValues = createStatechartFloat64Array(chartInputCount);
  for (let inputIndex = 0; inputIndex < chartInputCount; inputIndex++) {
    const chartGuard = chart;
    const input = chartGuard.inputs[inputIndex];
    inputValues[inputIndex] = input.kind === 'Boolean' ? (input.initialValue === 0 ? 0 : 1) : input.initialValue;
  }
  const regionCount = chartRegionCount;
  let regionStates = createStatechartInt32Array(regionCount, 0);
  for (let regionIndex = 0; regionIndex < regionCount; regionIndex++) {
    regionStates[regionIndex] = chart.regions[regionIndex].initialStateIndex;
  }
  initializeStatechartInstanceFields(
    out,
    chart,
    inputValues,
    createStatechartFloat32Array(regionCount),
    createStatechartFloat64Array(regionCount),
    createStatechartFloat64Array(regionCount),
    regionStates,
    createStatechartInt32Array(regionCount, -1),
  );
}

function getStatechartTransitionCount(chart: Statechart, regionIndex: number, sourceStateIndex: number): number {
  const region = chart.regions[regionIndex >>> 0];
  if (sourceStateIndex < 0 || sourceStateIndex >>> 0 >= region.states.length) {
    throw new RangeError(`Statechart region ${regionIndex} has an invalid active state`);
  }
  return region.states[sourceStateIndex >>> 0].transitions.length;
}

function invalidRegionExplanation(regionIndex: number): StatechartTransitionExplanation {
  return {
    blend: -1,
    conditionIndex: -1,
    regionIndex,
    sourceStateIndex: -1,
    status: 'InvalidRegion',
    targetStateIndex: -1,
    transitionIndex: -1,
  };
}

export function setStatechartBooleanInput(instance: StatechartInstance, inputIndex: number, value: boolean): void {
  assertStatechartInputKind(instance, inputIndex, 'Boolean');
  let current = instance;
  current.inputValues[inputIndex >>> 0] = value ? 1 : 0;
}

export function setStatechartNumberInput(instance: StatechartInstance, inputIndex: number, value: number): void {
  assertStatechartInputKind(instance, inputIndex, 'Number');
  let current = instance;
  current.inputValues[inputIndex >>> 0] = value;
}

export function setStatechartRegionDuration(instance: StatechartInstance, regionIndex: number, duration: number): void {
  const len = instance.regionDuration.length;
  if (!isStatechartInteger(regionIndex) || regionIndex < 0 || regionIndex >>> 0 >= len) {
    throw new RangeError(`Statechart region index ${regionIndex} is out of range`);
  }
  if (!Number.isFinite(duration) || duration < 0) {
    throw new RangeError('Statechart region duration must be finite and non-negative');
  }
  instance.regionDuration[regionIndex >>> 0] = duration;
}

function validateStatechart(chart: Readonly<Statechart>): void {
  for (let inputIndex = 0; inputIndex < chart.inputs.length; inputIndex++) {
    const kind = chart.inputs[inputIndex].kind;
    if (kind !== 'Boolean' && kind !== 'Number' && kind !== 'Trigger') {
      throwStatechartUnknownInputKindTypeError(inputIndex, kind);
    }
  }
  for (let regionIndex = 0; regionIndex < chart.regions.length; regionIndex++) {
    const region = chart.regions[regionIndex];
    if (
      !isStatechartInteger(region.initialStateIndex) ||
      region.initialStateIndex < 0 ||
      region.initialStateIndex >>> 0 >= region.states.length
    ) {
      throw new RangeError(`Statechart region ${regionIndex} has an invalid initialStateIndex`);
    }
    for (let stateIndex = 0; stateIndex < region.states.length; stateIndex++) {
      const state = region.states[stateIndex];
      if (!isStatechartString(state.kind) || state.kind.length === 0) {
        throwStatechartTypeError(`Statechart region ${regionIndex} state ${stateIndex} has an invalid kind`);
      }
      for (let transitionIndex = 0; transitionIndex < state.transitions.length; transitionIndex++) {
        const transition = state.transitions[transitionIndex];
        if (!Number.isFinite(transition.durationMs) || transition.durationMs < 0) {
          throw new RangeError(
            `Statechart region ${regionIndex} state ${stateIndex} transition ${transitionIndex} has an invalid duration`,
          );
        }
        if (!Number.isFinite(transition.exitTimeRatio) || transition.exitTimeRatio < -1) {
          throw new RangeError(
            `Statechart region ${regionIndex} state ${stateIndex} transition ${transitionIndex} has an invalid exit time`,
          );
        }
        if (
          !isStatechartInteger(transition.targetStateIndex) ||
          transition.targetStateIndex < 0 ||
          transition.targetStateIndex >>> 0 >= region.states.length
        ) {
          throw new RangeError(
            `Statechart region ${regionIndex} state ${stateIndex} transition ${transitionIndex} has an invalid target`,
          );
        }
        for (let conditionIndex = 0; conditionIndex < transition.conditions.length; conditionIndex++) {
          const condition = transition.conditions[conditionIndex];
          if (
            !isStatechartInteger(condition.inputIndex) ||
            condition.inputIndex < 0 ||
            condition.inputIndex >>> 0 >= chart.inputs.length
          ) {
            throw new RangeError(
              `Statechart region ${regionIndex} state ${stateIndex} transition ${transitionIndex} has an invalid input`,
            );
          }
          if (!isStatechartComparison(condition.comparison)) {
            throwStatechartTypeError(
              `Statechart region ${regionIndex} state ${stateIndex} transition ${transitionIndex} has an invalid comparison`,
            );
          }
        }
      }
    }
  }
}
