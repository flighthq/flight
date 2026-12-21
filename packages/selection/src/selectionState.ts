// Generated from crates/flight-selection/src/selection_state.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import type { NodeRef } from '@flighthq/node/contract';
import { createSignal, emitSignal } from '@flighthq/signals/contract';

import { isSameSelectionNode } from './nodeCompat.ts';
import type { SelectionSignals, SelectionState } from './selectionCompatTypes.ts';
import type { SelectionStateRuntime } from './types.ts';
import { selectionStateStateStore } from './types.ts';

interface SelectionMutation {
  previousActiveNode: NodeRef | null;
}

interface SelectionChangeEvent {
  selectedNodes: NodeRef[];
}

interface ActiveChangeEvent {
  activeNode: NodeRef | null;
}

function createSelectionStateCore(): SelectionState {
  let out: SelectionState = allocateEntity<SelectionState>();
  initializeSelectionStateCore(out);
  return out;
}

function initializeSelectionStateCore(out: SelectionState): void {
  selectionStateStateStore.set(out, {
    activeNode: null,
    selectedNodeSet: [],
    selectedNodes: [],
    signals: { onActiveChange: createSignal(), onChange: createSignal() },
  });
}

function addNodeMutation(runtime: SelectionStateRuntime, node: Readonly<NodeRef>): SelectionMutation | null {
  if (containsNode(runtime.selectedNodeSet, node)) {
    return null;
  }
  const previousActiveNode = runtime.activeNode;
  runtime.selectedNodes.push(node);
  runtime.selectedNodeSet.push(node);
  runtime.activeNode = node;
  return { previousActiveNode };
}

function clearSelectionMutation(runtime: SelectionStateRuntime): SelectionMutation | null {
  if (runtime.selectedNodes.length === 0) {
    return null;
  }
  const previousActiveNode = runtime.activeNode;
  runtime.selectedNodes.length = 0;
  runtime.selectedNodeSet.length = 0;
  runtime.activeNode = null;
  return { previousActiveNode };
}

function addNodeToSelectionCore(state: SelectionState, node: Readonly<NodeRef>): void {
  const mutation = addNodeMutation(selectionStateStateStore.get(state)!, node);
  if (mutation === null) {
    return;
  }
  emitSelectionChanges(state, mutation!.previousActiveNode ?? null);
}

function clearSelectionCore(state: SelectionState): void {
  const mutation = clearSelectionMutation(selectionStateStateStore.get(state)!);
  if (mutation === null) {
    return;
  }
  emitSelectionChanges(state, mutation!.previousActiveNode ?? null);
}

function containsNode(nodes: Readonly<NodeRef[]>, node: Readonly<NodeRef>): boolean {
  return nodes.some((selected) => isSameSelectionNode(selected, node));
}

function lastNode(nodes: Readonly<NodeRef[]>): NodeRef | null {
  if (nodes.length === 0) {
    return null;
  }
  return nodes[nodes.length - 1];
}

function emitSelectionChanges(state: SelectionState, previousActiveNode: NodeRef | null): void {
  let changeEvent: SelectionChangeEvent | null;
  {
    const runtime = selectionStateStateStore.get(state)!;
    const selectedNodes: Readonly<NodeRef[]> = runtime.selectedNodes;
    changeEvent = runtime.signals.onChange.data !== null ? { selectedNodes: selectedNodes.slice() } : null;
  }
  if (changeEvent !== null) {
    const event = changeEvent;
    const signals = getSelectionSignalsCore(state);
    emitSignal(signals.onChange, event.selectedNodes);
  }
  let activeEvent: ActiveChangeEvent | null;
  {
    const runtime = selectionStateStateStore.get(state)!;
    activeEvent = sameOptionalNode(previousActiveNode, runtime.activeNode) ? null : { activeNode: runtime.activeNode };
  }
  if (activeEvent !== null) {
    const event = activeEvent;
    const signals = getSelectionSignalsCore(state);
    emitSignal(signals.onActiveChange, event.activeNode);
  }
}

function getActiveNodeCore(state: SelectionState): NodeRef | null {
  return selectionStateStateStore.get(state)!.activeNode;
}

function getSelectedNodesCore(out: NodeRef[], state: SelectionState): void {
  out.length = 0;
  const selectedNodes = selectionStateStateStore.get(state)!.selectedNodes.slice();
  for (const node of selectedNodes) {
    out.push(node);
  }
}

function getSelectionCountCore(state: SelectionState): number {
  return selectionStateStateStore.get(state)!.selectedNodes.length;
}

function getSelectionSignalsCore(state: SelectionState): SelectionSignals {
  return selectionStateStateStore.get(state)!.signals;
}

function hasSelectionCore(state: SelectionState): boolean {
  return selectionStateStateStore.get(state)!.selectedNodes.length !== 0;
}

function isNodeSelectedCore(state: SelectionState, node: Readonly<NodeRef>): boolean {
  return containsNode(selectionStateStateStore.get(state)!.selectedNodeSet, node);
}

function removeNodeMutation(runtime: SelectionStateRuntime, node: Readonly<NodeRef>): SelectionMutation | null {
  if (!containsNode(runtime.selectedNodeSet, node)) {
    return null;
  }
  const previousActiveNode = runtime.activeNode;
  const selectedNodeSet: NodeRef[] = runtime.selectedNodeSet;
  {
    const keep: (item: (typeof selectedNodeSet)[number]) => boolean = (selected) =>
      !isSameSelectionNode(selected, node);
    let kept = 0;
    let retainIndex = 0;
    try {
      for (; retainIndex < selectedNodeSet.length; retainIndex++) {
        const item = selectedNodeSet[retainIndex];
        if (keep(item)) {
          selectedNodeSet[kept] = item;
          kept++;
        }
      }
    } finally {
      const retainLength = selectedNodeSet.length;
      for (let rest = retainIndex; rest < retainLength; rest++) {
        selectedNodeSet[kept + rest - retainIndex] = selectedNodeSet[rest];
      }
      selectedNodeSet.length = kept + retainLength - retainIndex;
    }
  }
  const selectedNodes: NodeRef[] = runtime.selectedNodes;
  {
    const keep: (item: (typeof selectedNodes)[number]) => boolean = (selected) => !isSameSelectionNode(selected, node);
    let kept = 0;
    let retainIndex = 0;
    try {
      for (; retainIndex < selectedNodes.length; retainIndex++) {
        const item = selectedNodes[retainIndex];
        if (keep(item)) {
          selectedNodes[kept] = item;
          kept++;
        }
      }
    } finally {
      const retainLength = selectedNodes.length;
      for (let rest = retainIndex; rest < retainLength; rest++) {
        selectedNodes[kept + rest - retainIndex] = selectedNodes[rest];
      }
      selectedNodes.length = kept + retainLength - retainIndex;
    }
  }
  if (sameOptionalNode(runtime.activeNode, node)) {
    runtime.activeNode = lastNode(runtime.selectedNodes);
  }
  return { previousActiveNode };
}

function removeNodeFromSelectionCore(state: SelectionState, node: Readonly<NodeRef>): void {
  const mutation = removeNodeMutation(selectionStateStateStore.get(state)!, node);
  if (mutation === null) {
    return;
  }
  emitSelectionChanges(state, mutation!.previousActiveNode ?? null);
}

function sameNodeList(a: Readonly<NodeRef[]>, b: Readonly<NodeRef[]>): boolean {
  if (a.length !== b.length) {
    return false;
  }
  for (let index = 0; index < a.length; index++) {
    if (!isSameSelectionNode(a[index], b[index])) {
      return false;
    }
  }
  return true;
}

function sameOptionalNode(a: Readonly<NodeRef | null>, b: Readonly<NodeRef | null>): boolean {
  if (a !== null) {
    const aNode = a;
    if (b !== null) {
      const bNode = b;
      return isSameSelectionNode(aNode, bNode);
    }
    return false;
  }
  return b === null;
}

function replaceSelectionMutation(runtime: SelectionStateRuntime, selectedNodes: NodeRef[]): SelectionMutation | null {
  if (sameNodeList(runtime.selectedNodes, selectedNodes)) {
    return null;
  }
  const previousActiveNode = runtime.activeNode;
  runtime.selectedNodeSet = selectedNodes.slice();
  runtime.selectedNodes = selectedNodes;
  runtime.activeNode = lastNode(runtime.selectedNodes);
  return { previousActiveNode };
}

function selectAllNodesCore(state: SelectionState, candidates: Readonly<NodeRef[]>): void {
  let selectedNodes: NodeRef[] = [];
  for (const candidate of candidates) {
    if (!containsNode(selectedNodes, candidate)) {
      selectedNodes.push(candidate);
    }
  }
  const mutation = replaceSelectionMutation(selectionStateStateStore.get(state)!, selectedNodes);
  if (mutation === null) {
    return;
  }
  emitSelectionChanges(state, mutation!.previousActiveNode ?? null);
}

function selectNodeCore(state: SelectionState, node: Readonly<NodeRef>): void {
  const mutation = replaceSelectionMutation(selectionStateStateStore.get(state)!, [node]);
  if (mutation === null) {
    return;
  }
  emitSelectionChanges(state, mutation!.previousActiveNode ?? null);
}

function toggleNodeSelectionCore(state: SelectionState, node: Readonly<NodeRef>): void {
  if (isNodeSelectedCore(state, node)) {
    removeNodeFromSelectionCore(state, node);
  } else {
    addNodeToSelectionCore(state, node);
  }
}

export {
  addNodeToSelectionCore,
  clearSelectionCore,
  createSelectionStateCore,
  getActiveNodeCore,
  getSelectedNodesCore,
  getSelectionCountCore,
  getSelectionSignalsCore,
  hasSelectionCore,
  initializeSelectionStateCore,
  isNodeSelectedCore,
  removeNodeFromSelectionCore,
  selectAllNodesCore,
  selectNodeCore,
  toggleNodeSelectionCore,
};
