import type { Cursor, HitArea, NodeInteractionState as NodeInteractionStateRaw } from '@flighthq/interaction/contract';
import {
  createNodeInteractionState,
  enableNodeInteractionState,
  getNodeInteractionState,
} from '@flighthq/interaction/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Node } from './node.ts';

export class NodeInteractionState extends Entity {
  declare readonly raw: NodeInteractionStateRaw;

  constructor(raw: NodeInteractionStateRaw = createNodeInteractionState()) {
    super(raw);
  }

  static create(): NodeInteractionState {
    return new NodeInteractionState(createNodeInteractionState());
  }

  /**
   * Returns the node's interaction-state cell, creating it on first use. Use this when about to write a
   * field; readers should prefer the typed getters, which treat an absent cell as defaults.
   */
  static enable(source: Node | NodeAny): NodeInteractionState {
    return NodeInteractionState.from(enableNodeInteractionState(source instanceof Entity ? source.raw : source));
  }

  static override from(raw: NodeInteractionStateRaw): NodeInteractionState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NodeInteractionState(raw);
    if (wrapper instanceof NodeInteractionState) return wrapper;
    throw new TypeError('Cannot create NodeInteractionState: the entity already has a different wrapper');
  }

  /** Raw interaction-state cell, or `null` if the node has never had one enabled. */
  static get(source: Node | Readonly<NodeAny>): NodeInteractionState | null {
    const raw = getNodeInteractionState(source instanceof Entity ? source.raw : source);
    return raw === null || raw === undefined ? raw : NodeInteractionState.from(raw);
  }

  get childrenHitTestEnabled(): boolean {
    return this.raw.childrenHitTestEnabled;
  }

  set childrenHitTestEnabled(value: boolean) {
    this.raw.childrenHitTestEnabled = value;
  }

  get cursor(): Cursor | null {
    return this.raw.cursor;
  }

  set cursor(value: Cursor | null) {
    this.raw.cursor = value;
  }

  get focusable(): boolean {
    return this.raw.focusable;
  }

  set focusable(value: boolean) {
    this.raw.focusable = value;
  }

  get hitArea(): HitArea | null {
    return this.raw.hitArea;
  }

  set hitArea(value: HitArea | null) {
    this.raw.hitArea = value;
  }

  get hitTestEnabled(): boolean {
    return this.raw.hitTestEnabled;
  }

  set hitTestEnabled(value: boolean) {
    this.raw.hitTestEnabled = value;
  }

  get pointerDoubleClickEnabled(): boolean {
    return this.raw.pointerDoubleClickEnabled;
  }

  set pointerDoubleClickEnabled(value: boolean) {
    this.raw.pointerDoubleClickEnabled = value;
  }

  get tabIndex(): number {
    return this.raw.tabIndex;
  }

  set tabIndex(value: number) {
    this.raw.tabIndex = value;
  }
}
