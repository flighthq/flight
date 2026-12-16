import type { AabbLike, Vector3Like } from '@flighthq/geometry/contract';
import type { LightProbe as LightProbeRaw, LightProbeGrid as LightProbeGridRaw } from '@flighthq/lighting/contract';
import { createLightProbeGrid, sampleLightProbeGrid } from '@flighthq/lighting/contract';

import type { Aabb } from './aabb.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector3 } from './vector3.ts';

export class LightProbeGrid extends Entity {
  declare readonly raw: LightProbeGridRaw;

  constructor(raw: LightProbeGridRaw) {
    super(raw);
  }

  /**
   * Allocates a grid of probes over `bounds`. `probes` is stored by reference (it is the caller's array,
   * shared not copied) while `resolution` and `bounds` are copied into owned values.
   *
   * Throws when `probes.length` does not equal `resolution.x * resolution.y * resolution.z`. This is a
   * precondition, not a runtime failure: every index the sampler computes is derived from `resolution`,
   * so a mismatched array makes reads either out of range or silently off-by-a-plane, and no sentinel a
   * caller could check afterwards would localize the mistake as well as failing here does.
   */
  static create(
    probes: readonly LightProbeRaw[],
    bounds: Aabb | Readonly<AabbLike>,
    resolution: Vector3 | Readonly<Vector3Like>,
  ): LightProbeGrid {
    return new LightProbeGrid(
      createLightProbeGrid(
        probes,
        bounds instanceof Entity ? bounds.raw : bounds,
        resolution instanceof Entity ? resolution.raw : resolution,
      ),
    );
  }

  static override from(raw: LightProbeGridRaw): LightProbeGrid {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LightProbeGrid(raw);
    if (wrapper instanceof LightProbeGrid) return wrapper;
    throw new TypeError('Cannot create LightProbeGrid: the entity already has a different wrapper');
  }

  get bounds(): AabbLike {
    return this.raw.bounds;
  }

  set bounds(value: AabbLike) {
    this.raw.bounds = value;
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get probes(): readonly LightProbeRaw[] {
    return this.raw.probes;
  }

  set probes(value: readonly LightProbeRaw[]) {
    this.raw.probes = value;
  }

  get resolution(): Vector3Like {
    return this.raw.resolution;
  }

  set resolution(value: Vector3Like) {
    this.raw.resolution = value;
  }

  /**
   * Writes the trilinearly interpolated SH coefficients at world-space `position` into `out`
   * (`LIGHT_PROBE_SH_FLOATS` floats). Returns false — leaving `out` untouched — when the grid is
   * disabled, has no probes, or has no ENABLED probe among the eight corners around `position`.
   *
   * A position outside the bounds clamps to the boundary rather than missing, so a surface just outside
   * a baked volume keeps the nearest lighting instead of going black. Disabled corners are dropped and
   * the remaining weights renormalized, so switching one probe off dims nothing around it; it just stops
   * voting. An axis whose resolution is 1 contributes no interpolation along that axis.
   *
   * Alias-safe: accumulation happens in a scratch buffer, so `out` may be a probe's own `shCoefficients`.
   */
  sample(position: Vector3 | Readonly<Vector3Like>, out: Float32Array): boolean {
    return sampleLightProbeGrid(out, position instanceof Entity ? position.raw : position, this.raw);
  }
}
