import type { Node as NodeRaw, NodeFields, NodeOrderList as NodeOrderListRaw } from '@flighthq/node/contract';
import type {
  Skeleton2DAnimationTargetKind,
  Skeleton2DDrawOrderAnimationTarget as Skeleton2DDrawOrderAnimationTargetRaw,
} from '@flighthq/skeleton2d/contract';
import { createSkeleton2DDrawOrderAnimationTarget } from '@flighthq/skeleton2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { NodeOrderList } from './nodeOrderList.ts';

export class Skeleton2DDrawOrderAnimationTarget extends Entity {
  declare readonly raw: Skeleton2DDrawOrderAnimationTargetRaw<any>;

  constructor(raw: Skeleton2DDrawOrderAnimationTargetRaw<any>) {
    super(raw);
  }

  static create<Fields extends object = NodeFields>(
    nodes: readonly (NodeRaw<Fields> | null)[],
    orderList: NodeOrderList | NodeOrderListRaw<Fields>,
  ): Skeleton2DDrawOrderAnimationTarget {
    return new Skeleton2DDrawOrderAnimationTarget(
      createSkeleton2DDrawOrderAnimationTarget(nodes, orderList instanceof Entity ? orderList.raw : orderList),
    );
  }

  static override from(raw: Skeleton2DDrawOrderAnimationTargetRaw<any>): Skeleton2DDrawOrderAnimationTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Skeleton2DDrawOrderAnimationTarget
        ? (new Class(raw) as Skeleton2DDrawOrderAnimationTarget)
        : new Skeleton2DDrawOrderAnimationTarget(raw);
    }
    if (wrapper instanceof Skeleton2DDrawOrderAnimationTarget) return wrapper;
    throw new TypeError('Cannot create Skeleton2DDrawOrderAnimationTarget: the entity already has a different wrapper');
  }

  get kind(): Skeleton2DAnimationTargetKind {
    return this.raw.kind;
  }

  set kind(value: Skeleton2DAnimationTargetKind) {
    this.raw.kind = value;
  }

  get nodes(): Skeleton2DDrawOrderAnimationTargetRaw<any>['nodes'] {
    return this.raw.nodes;
  }

  set nodes(value: Skeleton2DDrawOrderAnimationTargetRaw<any>['nodes']) {
    this.raw.nodes = value;
  }

  get orderList(): NodeOrderList {
    const raw = this.raw.orderList;
    return NodeOrderList.from(raw);
  }

  set orderList(value: NodeOrderList | NodeOrderListRaw<any>) {
    this.raw.orderList = value instanceof Entity ? value.raw : value;
  }
}
