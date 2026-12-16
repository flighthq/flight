import type {
  Attachment2D,
  Skeleton2DAnimationTargetKind,
  Skeleton2DSlotAnimationPath,
  Skeleton2DSlotAnimationTarget as Skeleton2DSlotAnimationTargetRaw,
} from '@flighthq/skeleton2d/contract';
import { createSkeleton2DSlotAnimationTarget } from '@flighthq/skeleton2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Skeleton2DSlotAnimationTarget extends Entity {
  declare readonly raw: Skeleton2DSlotAnimationTargetRaw;

  constructor(raw: Skeleton2DSlotAnimationTargetRaw) {
    super(raw);
  }

  static create(
    slotIndex: number,
    path: Skeleton2DSlotAnimationPath,
    attachments?: readonly (Attachment2D | null)[] | null,
  ): Skeleton2DSlotAnimationTarget {
    return new Skeleton2DSlotAnimationTarget(createSkeleton2DSlotAnimationTarget(slotIndex, path, attachments));
  }

  static override from(raw: Skeleton2DSlotAnimationTargetRaw): Skeleton2DSlotAnimationTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Skeleton2DSlotAnimationTarget
        ? (new Class(raw) as Skeleton2DSlotAnimationTarget)
        : new Skeleton2DSlotAnimationTarget(raw);
    }
    if (wrapper instanceof Skeleton2DSlotAnimationTarget) return wrapper;
    throw new TypeError('Cannot create Skeleton2DSlotAnimationTarget: the entity already has a different wrapper');
  }

  get attachments(): readonly (Attachment2D | null)[] | null | undefined {
    return this.raw.attachments;
  }

  set attachments(value: readonly (Attachment2D | null)[] | null | undefined) {
    this.raw.attachments = value;
  }

  get kind(): Skeleton2DAnimationTargetKind {
    return this.raw.kind;
  }

  set kind(value: Skeleton2DAnimationTargetKind) {
    this.raw.kind = value;
  }

  get path(): Skeleton2DSlotAnimationPath {
    return this.raw.path;
  }

  set path(value: Skeleton2DSlotAnimationPath) {
    this.raw.path = value;
  }

  get slotIndex(): number {
    return this.raw.slotIndex;
  }

  set slotIndex(value: number) {
    this.raw.slotIndex = value;
  }
}
