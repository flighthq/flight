import type { LinearColor as LinearColorRaw } from '@flighthq/color/contract';
import { allocateLinearColor, lerpLinearColor, packLinearToColor, unpackColorToLinear } from '@flighthq/color/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class LinearColor extends Entity {
  declare readonly raw: LinearColorRaw;

  constructor(raw: LinearColorRaw = allocateLinearColor()) {
    super(raw);
  }

  /**
   * Allocates a fresh zeroed `LinearColor` for use as an `unpackColorToLinear` out parameter.
   */
  static create(): LinearColor {
    return new LinearColor(allocateLinearColor());
  }

  static override from(raw: LinearColorRaw): LinearColor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LinearColor(raw);
    if (wrapper instanceof LinearColor) return wrapper;
    throw new TypeError('Cannot create LinearColor: the entity already has a different wrapper');
  }

  get a(): number {
    return this.raw.a;
  }

  set a(value: number) {
    this.raw.a = value;
  }

  get b(): number {
    return this.raw.b;
  }

  set b(value: number) {
    this.raw.b = value;
  }

  get g(): number {
    return this.raw.g;
  }

  set g(value: number) {
    this.raw.g = value;
  }

  get r(): number {
    return this.raw.r;
  }

  set r(value: number) {
    this.raw.r = value;
  }

  /**
   * Linearly interpolates between two LinearColors in linear space and writes the result to
   * `out`. `t` is clamped to [0, 1]. Alias-safe: reads all input values before writing `out`.
   */
  lerp(end: LinearColor | Readonly<LinearColorRaw>, t: number, out: LinearColor = this): LinearColor {
    lerpLinearColor(out.raw, this.raw, end instanceof Entity ? end.raw : end, t);
    return out;
  }

  /**
   * Packs a linear-space RGBA float color to a `0xRRGGBBAA` integer (the inverse of
   * `unpackColorToLinear`). RGB channels are gamma-encoded to sRGB; alpha passes through
   * unchanged (alpha is linear coverage, never gamma-encoded). Channels are clamped to [0, 1].
   */
  packToColor(): number {
    return packLinearToColor(this.raw);
  }

  /**
   * The single sRGB-to-linear decode seam for the whole SDK: packed `0xRRGGBBAA` is
   * sRGB-albedo, so RGB is gamma-decoded to linear while alpha passes through unchanged
   * (alpha is already linear coverage, never gamma-encoded). Writes four floats in [0, 1]
   * into `out`. A packed 8-bit integer cannot carry HDR -- light and emissive
   * radiance is `unpackColorToLinear(out, color) * intensity`, computed by the caller.
   * Backends must not re-decode packed colors; they consume this output.
   */
  unpackColorTo(color: number): this {
    unpackColorToLinear(this.raw, color);
    return this;
  }
}
