import type {
  SelectionModifierState,
  SelectionSignals,
  SelectionState as SelectionStateRaw,
} from '@flighthq/selection/contract';
import {
  addNodeToSelection,
  applyPointerSelectionPolicy,
  applyPointerUpSelectionPolicy,
  clearSelection,
  createSelectionState,
  getSelectionCount,
  getSelectionSignals,
  hasSelection,
  removeNodeFromSelection,
  toggleNodeSelection,
} from '@flighthq/selection/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SelectionState extends Entity {
  declare readonly raw: SelectionStateRaw<any>;

  constructor(raw: SelectionStateRaw<any> = createSelectionState()) {
    super(raw);
  }

  static create(): SelectionState {
    return new SelectionState(createSelectionState());
  }

  static override from(raw: SelectionStateRaw<any>): SelectionState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SelectionState(raw);
    if (wrapper instanceof SelectionState) return wrapper;
    throw new TypeError('Cannot create SelectionState: the entity already has a different wrapper');
  }

  get count(): number {
    return getSelectionCount(this.raw);
  }

  get signals(): Readonly<SelectionSignals<any>> {
    return getSelectionSignals(this.raw);
  }

  addNodeTo(node: any): void {
    addNodeToSelection(this.raw, node);
  }

  applyPointerPolicy(hit: any | null, modifiers: Readonly<SelectionModifierState>): void {
    applyPointerSelectionPolicy(this.raw, hit, modifiers);
  }

  applyPointerUpPolicy(hit: any | null, modifiers: Readonly<SelectionModifierState>, didDrag: boolean): void {
    applyPointerUpSelectionPolicy(this.raw, hit, modifiers, didDrag);
  }

  clear(): void {
    clearSelection(this.raw);
  }

  has(): boolean {
    return hasSelection(this.raw);
  }

  removeNodeFrom(node: any): void {
    removeNodeFromSelection(this.raw, node);
  }

  toggleNode(node: any): void {
    toggleNodeSelection(this.raw, node);
  }
}
