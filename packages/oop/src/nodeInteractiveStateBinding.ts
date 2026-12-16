import type {
  NodeInteractiveStateBinding as NodeInteractiveStateBindingRaw,
  NodeInteractiveStateFlags,
} from '@flighthq/interaction/contract';
import {
  applyNodeInteractiveStates,
  createNodeInteractiveStateBinding,
  disposeNodeInteractiveStateBinding,
} from '@flighthq/interaction/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type {
  FlightDocumentInteractiveStateTransitionDescriptor,
  FlightDocumentInteractiveStates,
  FlightDocumentSchemaRegistry,
} from '@flighthq/scene-document/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Node } from './node.ts';

export class NodeInteractiveStateBinding extends Entity {
  declare readonly raw: NodeInteractiveStateBindingRaw;

  constructor(raw: NodeInteractiveStateBindingRaw) {
    super(raw);
  }

  static createNodeInteractiveStateBinding(
    node: Node | NodeAny,
    interactiveStates: Readonly<FlightDocumentInteractiveStates>,
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    transition?: Readonly<FlightDocumentInteractiveStateTransitionDescriptor> | null,
  ): NodeInteractiveStateBinding | null {
    const raw = createNodeInteractiveStateBinding(
      node instanceof Entity ? node.raw : node,
      interactiveStates,
      schemas,
      transition,
    );
    return raw === null || raw === undefined ? raw : NodeInteractiveStateBinding.from(raw);
  }

  static override from(raw: NodeInteractiveStateBindingRaw): NodeInteractiveStateBinding {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new NodeInteractiveStateBinding(raw);
    if (wrapper instanceof NodeInteractiveStateBinding) return wrapper;
    throw new TypeError('Cannot create NodeInteractiveStateBinding: the entity already has a different wrapper');
  }

  applys(flags: Readonly<NodeInteractiveStateFlags>): boolean {
    return applyNodeInteractiveStates(this.raw, flags);
  }

  dispose(): void {
    disposeNodeInteractiveStateBinding(this.raw);
  }
}
