import type { EntityConstruction } from '@flighthq/entity/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import type { NodeRef, getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import type { Path } from '@flighthq/path/contract';

import {
  addLassoSelectionPointCore,
  beginLassoSelectionCore,
  createLassoSelectionCore,
  endLassoSelectionCore,
  findNodesInLassoSelectionInto,
  getLassoSelectionPathCore,
  initializeLassoSelectionCore,
} from './lassoSelection.ts';
import {
  beginMarqueeSelectionCore,
  createMarqueeSelectionCore,
  endMarqueeSelectionCore,
  findNodesInMarqueeSelectionInto,
  getMarqueeRectangleCore,
  updateMarqueeSelectionCore,
} from './marqueeSelection.ts';
import { applyPointerSelectionPolicyCore, applyPointerUpSelectionPolicyCore } from './pointerSelectionPolicy.ts';
import type {
  LassoSelection,
  MarqueeSelection,
  MarqueeSelectionMode,
  SelectionModifierState,
  SelectionSignals,
  SelectionState,
} from './selectionCompatTypes.ts';
import {
  addNodeToSelectionCore,
  clearSelectionCore,
  createSelectionStateCore,
  getActiveNodeCore,
  getSelectedNodesCore,
  getSelectionCountCore,
  getSelectionSignalsCore,
  hasSelectionCore,
  isNodeSelectedCore,
  removeNodeFromSelectionCore,
  selectAllNodesCore,
  selectNodeCore,
  toggleNodeSelectionCore,
} from './selectionState.ts';

type BoundsNodeAny = Parameters<typeof getNodeLocalBoundsRectangle>[0];

export function addLassoSelectionPoint(selection: LassoSelection, x: number, y: number): void {
  addLassoSelectionPointCore(selection as LassoSelection, x, y);
}

export function addNodeToSelection<NodeType extends NodeRef>(state: SelectionState<NodeType>, node: NodeType): void {
  addNodeToSelectionCore(state as SelectionState, node as NodeRef);
}

export function applyPointerSelectionPolicy<NodeType extends NodeRef>(
  state: SelectionState<NodeType>,
  hit: NodeType | null,
  modifiers: Readonly<SelectionModifierState>,
): void {
  applyPointerSelectionPolicyCore(state as SelectionState, hit as NodeRef | null, modifiers as SelectionModifierState);
}

export function applyPointerUpSelectionPolicy<NodeType extends NodeRef>(
  state: SelectionState<NodeType>,
  hit: NodeType | null,
  modifiers: Readonly<SelectionModifierState>,
  didDrag: boolean,
): void {
  applyPointerUpSelectionPolicyCore(
    state as SelectionState,
    hit as NodeRef | null,
    modifiers as SelectionModifierState,
    didDrag,
  );
}

export function beginLassoSelection(selection: LassoSelection, startX: number, startY: number): void {
  beginLassoSelectionCore(selection as LassoSelection, startX, startY);
}

export function beginMarqueeSelection(selection: MarqueeSelection, startX: number, startY: number): void {
  beginMarqueeSelectionCore(selection as MarqueeSelection, startX, startY);
}

export function clearSelection<NodeType extends NodeRef>(state: SelectionState<NodeType>): void {
  clearSelectionCore(state as SelectionState);
}

export function createLassoSelection(): LassoSelection {
  return createLassoSelectionCore();
}

export function createMarqueeSelection(): MarqueeSelection {
  return createMarqueeSelectionCore();
}

export function createSelectionState<NodeType extends NodeRef = NodeRef>(): SelectionState<NodeType> {
  return createSelectionStateCore() as SelectionState<NodeType>;
}

export function endLassoSelection(selection: LassoSelection): Path {
  return endLassoSelectionCore(selection as LassoSelection) as Path;
}

export function endMarqueeSelection(selection: MarqueeSelection): Rectangle {
  return endMarqueeSelectionCore(selection as MarqueeSelection) as Rectangle;
}

export function findNodesInLassoSelection<NodeType extends BoundsNodeAny>(
  selection: Readonly<LassoSelection>,
  candidates: readonly NodeType[],
): NodeType[] {
  const matches: NodeRef[] = [];
  findNodesInLassoSelectionInto(matches, selection as Readonly<LassoSelection>, candidates as readonly NodeRef[]);
  return matches as NodeType[];
}

export function findNodesInMarqueeSelection<NodeType extends BoundsNodeAny>(
  selection: Readonly<MarqueeSelection>,
  candidates: readonly NodeType[],
  mode: MarqueeSelectionMode = 'intersect',
): NodeType[] {
  const matches: NodeRef[] = [];
  findNodesInMarqueeSelectionInto(
    matches,
    selection as Readonly<MarqueeSelection>,
    candidates as readonly NodeRef[],
    mode as MarqueeSelectionMode,
  );
  return matches as NodeType[];
}

export function getActiveNode<NodeType extends NodeRef>(state: SelectionState<NodeType>): NodeType | null {
  return getActiveNodeCore(state as SelectionState) as NodeType | null;
}

export function getLassoSelectionPath(selection: Readonly<LassoSelection>): Readonly<Path> {
  return getLassoSelectionPathCore(selection as Readonly<LassoSelection>);
}

export function getMarqueeRectangle(selection: Readonly<MarqueeSelection>): Readonly<Rectangle> {
  return getMarqueeRectangleCore(selection as Readonly<MarqueeSelection>);
}

export function getSelectedNodes<NodeType extends NodeRef>(state: SelectionState<NodeType>): readonly NodeType[] {
  const selected: NodeRef[] = [];
  getSelectedNodesCore(selected, state as SelectionState);
  return selected as unknown as readonly NodeType[];
}

export function getSelectionCount<NodeType extends NodeRef>(state: SelectionState<NodeType>): number {
  return getSelectionCountCore(state as SelectionState);
}

export function getSelectionSignals<NodeType extends NodeRef>(
  state: SelectionState<NodeType>,
): Readonly<SelectionSignals<NodeType>> {
  return getSelectionSignalsCore(state as SelectionState) as unknown as Readonly<SelectionSignals<NodeType>>;
}

export function hasSelection<NodeType extends NodeRef>(state: SelectionState<NodeType>): boolean {
  return hasSelectionCore(state as SelectionState);
}

export function initializeLassoSelection(out: EntityConstruction<LassoSelection>): void {
  initializeLassoSelectionCore(out as LassoSelection);
}

export function isNodeSelected<NodeType extends NodeRef>(state: SelectionState<NodeType>, node: NodeType): boolean {
  return isNodeSelectedCore(state as SelectionState, node as NodeRef);
}

export function removeNodeFromSelection<NodeType extends NodeRef>(
  state: SelectionState<NodeType>,
  node: NodeType,
): void {
  removeNodeFromSelectionCore(state as SelectionState, node as NodeRef);
}

export function selectAllNodes<NodeType extends NodeRef>(
  state: SelectionState<NodeType>,
  candidates: readonly NodeType[],
): void {
  selectAllNodesCore(state as SelectionState, candidates as readonly NodeRef[]);
}

export function selectNode<NodeType extends NodeRef>(state: SelectionState<NodeType>, node: NodeType): void {
  selectNodeCore(state as SelectionState, node as NodeRef);
}

export function toggleNodeSelection<NodeType extends NodeRef>(state: SelectionState<NodeType>, node: NodeType): void {
  toggleNodeSelectionCore(state as SelectionState, node as NodeRef);
}

export function updateMarqueeSelection(selection: MarqueeSelection, currentX: number, currentY: number): void {
  updateMarqueeSelectionCore(selection as MarqueeSelection, currentX, currentY);
}
