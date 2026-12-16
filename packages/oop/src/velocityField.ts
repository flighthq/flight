import type { NodeRef } from '@flighthq/node/contract';
import type {
  SourceId,
  Velocity2D,
  VelocityExplanation,
  VelocityField as VelocityFieldRaw,
  VelocitySample as VelocitySampleRaw,
} from '@flighthq/velocity/contract';
import {
  beginVelocityFrame,
  contributeTransformVelocity,
  contributeVelocity,
  createVelocityField,
  explainVelocity,
  getVelocity,
  hasVelocity,
  suppressVelocity,
} from '@flighthq/velocity/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Node } from './node.ts';

export class VelocityField extends Entity {
  declare readonly raw: VelocityFieldRaw;

  constructor(raw: VelocityFieldRaw = createVelocityField()) {
    super(raw);
  }

  static create(): VelocityField {
    return new VelocityField(createVelocityField());
  }

  static override from(raw: VelocityFieldRaw): VelocityField {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new VelocityField(raw);
    if (wrapper instanceof VelocityField) return wrapper;
    throw new TypeError('Cannot create VelocityField: the entity already has a different wrapper');
  }

  get frameId(): number {
    return this.raw.frameId;
  }

  set frameId(value: number) {
    this.raw.frameId = value;
  }

  get samples(): WeakMap<SourceId, VelocitySampleRaw> {
    return this.raw.samples;
  }

  set samples(value: WeakMap<SourceId, VelocitySampleRaw>) {
    this.raw.samples = value;
  }

  beginFrame(): void {
    beginVelocityFrame(this.raw);
  }

  contribute(source: SourceId, x: number, y: number): void {
    contributeVelocity(this.raw, source, x, y);
  }

  /**
   * The default velocity contributor. Walks `root`'s subtree top-down, deriving each node's
   * screen-space velocity from the delta of its world transform since the previous frame, then
   * commits the current world transform as the new previous. This is the "any transform is
   * velocity" baseline: a tween, physics step, camera move, or manual edit all change world
   * transforms and so produce velocity here for free.
   *
   * Nodes an explicit contributor already set this frame keep that velocity (their
   * `explicitFrameId` matches), but still have their previous transform updated, so order
   * relative to explicit contributors does not matter. Run once per frame after
   * `beginVelocityFrame`. Velocity is in node units; a producer scales by the render pixel ratio.
   */
  contributeTransform(root: Node | Readonly<NodeRef>): void {
    contributeTransformVelocity(this.raw, root instanceof Entity ? root.raw : root);
  }

  explain(source: SourceId): VelocityExplanation {
    return explainVelocity(this.raw, source);
  }

  get(source: SourceId, out: Velocity2D): void {
    getVelocity(this.raw, source, out);
  }

  has(source: SourceId): boolean {
    return hasVelocity(this.raw, source);
  }

  suppress(source: SourceId): void {
    suppressVelocity(this.raw, source);
  }
}
