import type { FlowGuardStateRef, FlowStack as FlowStackRaw, FlowState } from '@flighthq/flow/contract';
import {
  clearFlowStack,
  createFlowStack,
  getActiveFlowState,
  getFlowStackDepth,
  getFlowStackVisibleStates,
  popFlowState,
  pushFlowState,
  replaceFlowState,
  updateFlowStack,
} from '@flighthq/flow/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FlowStack extends Entity {
  declare readonly raw: FlowStackRaw;

  constructor(raw: FlowStackRaw = createFlowStack()) {
    super(raw);
  }

  static create(): FlowStack {
    return new FlowStack(createFlowStack());
  }

  static override from(raw: FlowStackRaw): FlowStack {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FlowStack(raw);
    if (wrapper instanceof FlowStack) return wrapper;
    throw new TypeError('Cannot create FlowStack: the entity already has a different wrapper');
  }

  /**
   * The active top of the stack, or None when the stack is empty.
   */
  get activeState(): FlowState | null {
    return getActiveFlowState(this.raw);
  }

  /**
   * The number of states on the stack.
   */
  get depth(): number {
    return getFlowStackDepth(this.raw);
  }

  get states(): FlowState[] {
    return this.raw.states;
  }

  set states(value: FlowState[]) {
    this.raw.states = value;
  }

  /**
   * Empty the stack, exiting every state top-to-bottom. Callbacks run after the stack write lock is
   * released, so they may re-enter other flow operations.
   */
  clear(): void {
    clearFlowStack(this.raw);
  }

  /**
   * Fill `out` (cleared first) with the render-visible states bottom-to-top.
   */
  getVisibleStates(out: FlowState[]): void {
    getFlowStackVisibleStates(out, this.raw);
  }

  /**
   * Pop the active top, exiting it and resuming the revealed state. None on an empty stack.
   */
  popState(): FlowState | null {
    return popFlowState(this.raw);
  }

  /**
   * Portable push behavior: pause the previous top, push, then enter. Target-native wrappers own the
   * balanced unwind scope and pass the depth they observed.
   */
  pushState(state: FlowState, guards: Readonly<FlowGuardStateRef>): void {
    pushFlowState(this.raw, state, guards);
  }

  /**
   * Portable replace behavior: swap the active top in place without touching the state beneath.
   */
  replaceState(state: FlowState, guards: Readonly<FlowGuardStateRef>): void {
    replaceFlowState(this.raw, state, guards);
  }

  /**
   * Tick one frame: the active top updates; each visited state with `updateBelow` also ticks the
   * state beneath it. Callbacks run with no lock held.
   */
  update(deltaTime: number): void {
    updateFlowStack(this.raw, deltaTime);
  }
}
