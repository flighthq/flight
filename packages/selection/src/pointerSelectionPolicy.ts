// Generated from crates/flight-selection/src/pointer_selection_policy.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { NodeRef } from '@flighthq/node/contract';

import type { SelectionModifierState, SelectionState } from './selectionCompatTypes.ts';
import {
  addNodeToSelectionCore,
  clearSelectionCore,
  isNodeSelectedCore,
  selectNodeCore,
  toggleNodeSelectionCore,
} from './selectionState.ts';

function applyPointerSelectionPolicyCore(
  state: SelectionState,
  hit: Readonly<NodeRef> | null,
  modifiers: Readonly<SelectionModifierState>,
): void {
  if (modifiers.altKey) {
    return;
  }
  if (hit === null) {
    if (!hasToggleModifier(modifiers)) {
      clearSelectionCore(state);
    }
    return;
  }
  if (hasToggleModifier(modifiers)) {
    if (modifiers.shiftKey && !isNodeSelectedCore(state, hit)) {
      addNodeToSelectionCore(state, hit);
    } else {
      toggleNodeSelectionCore(state, hit);
    }
    return;
  }
  if (!isNodeSelectedCore(state, hit)) {
    selectNodeCore(state, hit);
  }
}

function applyPointerUpSelectionPolicyCore(
  state: SelectionState,
  hit: Readonly<NodeRef> | null,
  modifiers: Readonly<SelectionModifierState>,
  didDrag: boolean,
): void {
  if (hit === null) {
    return;
  }
  if (didDrag || hasAnyModifier(modifiers) || !isNodeSelectedCore(state, hit)) {
    return;
  }
  selectNodeCore(state, hit);
}

function hasAnyModifier(modifiers: Readonly<SelectionModifierState>): boolean {
  return modifiers.altKey || hasToggleModifier(modifiers);
}

function hasToggleModifier(modifiers: Readonly<SelectionModifierState>): boolean {
  return modifiers.ctrlKey || modifiers.metaKey || modifiers.shiftKey;
}

export { applyPointerSelectionPolicyCore, applyPointerUpSelectionPolicyCore };
