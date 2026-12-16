import type { Node as NodeRaw, NodeAny, NodeFields, NodeSignals as NodeSignalsRaw } from '@flighthq/node/contract';
import { createNodeSignals, enableNodeSignals, getNodeSignals } from '@flighthq/node/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Node } from './node.ts';

export class NodeSignals extends Entity {
  declare readonly raw: NodeSignalsRaw;

  constructor(raw: NodeSignalsRaw = createNodeSignals()) {
    super(raw);
  }

  static create(): NodeSignals {
    return new NodeSignals(createNodeSignals());
  }

  static enable<Fields extends object = NodeFields>(source: Node | NodeRaw<Fields>): NodeSignals {
    return NodeSignals.from(enableNodeSignals(source instanceof Entity ? source.raw : source));
  }

  static override from(raw: NodeSignalsRaw): NodeSignals {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NodeSignals(raw);
    if (wrapper instanceof NodeSignals) return wrapper;
    throw new TypeError('Cannot create NodeSignals: the entity already has a different wrapper');
  }

  static get<Fields extends object = NodeFields>(source: Node | NodeRaw<Fields>): NodeSignals | null {
    const raw = getNodeSignals(source instanceof Entity ? source.raw : source);
    return raw === null || raw === undefined ? raw : NodeSignals.from(raw);
  }

  get onChildAdded(): Signal<NodeAny> {
    return this.raw.onChildAdded;
  }

  set onChildAdded(value: Signal<NodeAny>) {
    this.raw.onChildAdded = value;
  }

  get onChildRemoved(): Signal<NodeAny> {
    return this.raw.onChildRemoved;
  }

  set onChildRemoved(value: Signal<NodeAny>) {
    this.raw.onChildRemoved = value;
  }

  get onChildrenChanged(): Signal<void> {
    return this.raw.onChildrenChanged;
  }

  set onChildrenChanged(value: Signal<void>) {
    this.raw.onChildrenChanged = value;
  }

  get onChildrenOrderChanged(): Signal<void> {
    return this.raw.onChildrenOrderChanged;
  }

  set onChildrenOrderChanged(value: Signal<void>) {
    this.raw.onChildrenOrderChanged = value;
  }

  get onParentChanged(): Signal<void> {
    return this.raw.onParentChanged;
  }

  set onParentChanged(value: Signal<void>) {
    this.raw.onParentChanged = value;
  }
}
