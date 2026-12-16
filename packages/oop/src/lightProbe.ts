import type { Vector3 as Vector3Raw, Vector3Like } from '@flighthq/geometry/contract';
import type { LightProbe as LightProbeRaw } from '@flighthq/lighting/contract';
import { createLightProbe, setLightProbeShFromColors } from '@flighthq/lighting/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Vector3 } from './vector3.ts';

export class LightProbe extends Entity {
  declare readonly raw: LightProbeRaw;

  constructor(raw: LightProbeRaw) {
    super(raw);
  }

  /**
   * Allocates a probe at `position`. `shCoefficients` defaults to all zeros — a probe that contributes
   * no light — and when supplied is COPIED, so the caller keeps ownership of its buffer and a later
   * mutation of it cannot reach into the probe.
   *
   * Throws when `shCoefficients` is not exactly `LIGHT_PROBE_SH_FLOATS` long: a short buffer would leave
   * whole SH bands silently zero, which reads as a plausible dim probe rather than as the mistake it is.
   */
  static create(position: Vector3 | Readonly<Vector3Like>, shCoefficients?: Readonly<Float32Array>): LightProbe {
    return new LightProbe(createLightProbe(position instanceof Entity ? position.raw : position, shCoefficients));
  }

  static override from(raw: LightProbeRaw): LightProbe {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LightProbe(raw);
    if (wrapper instanceof LightProbe) return wrapper;
    throw new TypeError('Cannot create LightProbe: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get position(): Vector3 {
    const raw = this.raw.position;
    return Vector3.from(raw);
  }

  set position(value: Vector3 | Vector3Raw) {
    this.raw.position = value instanceof Entity ? value.raw : value;
  }

  get shCoefficients(): Float32Array {
    return this.raw.shCoefficients;
  }

  set shCoefficients(value: Float32Array) {
    this.raw.shCoefficients = value;
  }

  /**
   * Projects directional radiance samples into `target`'s nine L2 SH coefficients, replacing whatever
   * was there. `colors` holds linear RGB triplets and `directions` the matching unit vectors, both as
   * flat 3-float-per-sample arrays; the shorter of the two bounds how many samples are read.
   *
   * The samples are assumed to be distributed uniformly over the sphere, which is what lets each one
   * carry an equal solid angle of `4*PI / sampleCount`. Samples that are NOT uniform (a hemisphere, a
   * cube face, anything denser in one direction) will project with that bias baked in — this helper does
   * not weight by solid angle. Fewer than nine samples cannot determine nine coefficients; the result is
   * still the least-biased projection of what was given, not a fit.
   *
   * Zero samples leaves `target` all zeros, matching a fresh probe.
   */
  setShFromColors(colors: Readonly<Float32Array>, directions: Readonly<Float32Array>): void {
    setLightProbeShFromColors(this.raw, colors, directions);
  }
}
