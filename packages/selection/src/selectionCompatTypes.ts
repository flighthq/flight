import type { Entity } from '@flighthq/entity/contract';
import type { Signal } from '@flighthq/signals/contract';

import type { SelectionStateNodeTypeKey } from './selectionStateNodeTypeKey.ts';

export interface SelectionNode extends Entity {
  readonly data: Entity | null;
  enabled: boolean;
  kind: string;
  name: string | null;
}

/** Opaque freeform gesture state created and updated by @flighthq/selection. */
export interface LassoSelection extends Entity {}

/** Opaque rubber-band gesture state created and updated by @flighthq/selection. */
export interface MarqueeSelection extends Entity {}

export type MarqueeSelectionMode = 'contain' | 'intersect';

export interface SelectionModifierState {
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
}

export interface SelectionSignals<NodeType extends SelectionNode = SelectionNode> {
  onActiveChange: Signal<NodeType | null>;
  onChange: Signal<readonly NodeType[]>;
}

/** Ordered node selection. Its contents are mutated only through @flighthq/selection functions. */
export interface SelectionState<NodeType extends SelectionNode = SelectionNode> extends Entity {
  readonly [SelectionStateNodeTypeKey]?: NodeType;
}
