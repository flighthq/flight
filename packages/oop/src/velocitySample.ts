import type { Matrix as MatrixRaw } from '@flighthq/geometry/contract';
import type { Velocity2D, VelocitySample as VelocitySampleRaw } from '@flighthq/velocity/contract';
import { getVelocitySampleAt } from '@flighthq/velocity/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Matrix } from './matrix.ts';

export class VelocitySample extends Entity {
  declare readonly raw: VelocitySampleRaw;

  constructor(raw: VelocitySampleRaw) {
    super(raw);
  }

  static override from(raw: VelocitySampleRaw): VelocitySample {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new VelocitySample(raw);
    if (wrapper instanceof VelocitySample) return wrapper;
    throw new TypeError('Cannot create VelocitySample: the entity already has a different wrapper');
  }

  get explicitFrameId(): number {
    return this.raw.explicitFrameId;
  }

  set explicitFrameId(value: number) {
    this.raw.explicitFrameId = value;
  }

  get lastFrameId(): number {
    return this.raw.lastFrameId;
  }

  set lastFrameId(value: number) {
    this.raw.lastFrameId = value;
  }

  get previousWorldTransform(): Matrix | null {
    const raw = this.raw.previousWorldTransform;
    return raw === null || raw === undefined ? raw : Matrix.from(raw);
  }

  set previousWorldTransform(value: Matrix | MatrixRaw | null) {
    this.raw.previousWorldTransform = value instanceof Entity ? value.raw : value;
  }

  get velocity(): Velocity2D {
    return this.raw.velocity;
  }

  set velocity(value: Velocity2D) {
    this.raw.velocity = value;
  }

  /**
   * Returns the per-pixel screen-space velocity at local-space point
   * (`pointX`, `pointY`) by computing `current * p - previous * p` using
   * the sample's stored previous_world_transform and the node's current world
   * transform. Writes the result into `out`. Returns zero when the sample has
   * no previous transform.
   *
   * Use when the full affine delta (rotation + scale) at a specific point is
   * needed, such as when writing a per-pixel velocity buffer from a
   * screen-space fragment shader.
   */
  getAt(currentWorldTransform: Matrix | Readonly<MatrixRaw>, pointX: number, pointY: number, out: Velocity2D): void {
    getVelocitySampleAt(
      this.raw,
      currentWorldTransform instanceof Entity ? currentWorldTransform.raw : currentWorldTransform,
      pointX,
      pointY,
      out,
    );
  }
}
