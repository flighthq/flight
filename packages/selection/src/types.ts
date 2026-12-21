// Generated from crates/flight-selection/src/types.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { Rectangle } from '@flighthq/geometry/contract';
import type { NodeRef } from '@flighthq/node/contract';
import type { Path } from '@flighthq/path/contract';

import type { LassoSelection, MarqueeSelection, SelectionSignals, SelectionState } from './selectionCompatTypes.ts';

/**
 * The private lasso gesture runtime tier (TS `LassoSelectionRuntime`).
 */
export interface LassoSelectionRuntime {
  active: boolean;
  /**
   * The gesture's one path, shared: every read returns this same path (TS object identity).
   */
  path: Path;
}

/**
 * The private marquee gesture runtime tier (TS `MarqueeSelectionRuntime`).
 */
export interface MarqueeSelectionRuntime {
  active: boolean;
  rectangle: Rectangle;
  startX: number;
  startY: number;
}

/**
 * The private ordered-selection runtime tier (TS `SelectionStateRuntime`).
 */
export interface SelectionStateRuntime {
  activeNode: NodeRef | null;
  selectedNodeSet: NodeRef[];
  selectedNodes: NodeRef[];
  signals: SelectionSignals;
}

// Crate-private `LassoSelection.state`, keyed by entity identity and reachable only from this package's modules.
const lassoSelectionStateStore = /* @__PURE__ */ new WeakMap<Readonly<LassoSelection>, LassoSelectionRuntime>();

export { lassoSelectionStateStore };

// Crate-private `MarqueeSelection.state`, keyed by entity identity and reachable only from this package's modules.
const marqueeSelectionStateStore = /* @__PURE__ */ new WeakMap<Readonly<MarqueeSelection>, MarqueeSelectionRuntime>();

export { marqueeSelectionStateStore };

// Crate-private `SelectionState.state`, keyed by entity identity and reachable only from this package's modules.
const selectionStateStateStore = /* @__PURE__ */ new WeakMap<Readonly<SelectionState>, SelectionStateRuntime>();

export { selectionStateStateStore };
