import type {
  ColorLut as ColorLutRaw,
  ColorLutCache as ColorLutCacheRaw,
  ColorTransformFunction,
} from '@flighthq/adjustments/contract';
import { bakeColorLut, bakeColorLutForRun, sampleColorLut } from '@flighthq/adjustments/contract';

import type { ColorLutCache } from './colorLutCache.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class ColorLut extends Entity {
  declare readonly raw: ColorLutRaw;

  constructor(raw: ColorLutRaw) {
    super(raw);
  }

  /**
   * Bakes a stack of rgb→rgb transforms into one `ColorLut` of `size` cells per axis. The transforms apply
   * left-to-right (index 0 first) at each cell's unit-cube coordinate; an empty stack yields the identity
   * LUT. Evaluating the composed function once per cell is the whole point — arbitrary nonlinear stacks
   * collapse to a single texture without a per-op pass. Allocates the LUT. Baking is CPU-only (do it once
   * per stack, not per frame); larger `size` reduces banding at an `O(size³)` cost.
   */
  static bake(transforms: ReadonlyArray<ColorTransformFunction>, size?: number): ColorLut {
    return ColorLut.from(bakeColorLut(transforms, size));
  }

  static bakeForRun(
    cache: ColorLutCache | ColorLutCacheRaw,
    run: ReadonlyArray<Readonly<{ kind: string }>>,
    size?: number,
  ): ColorLut {
    return ColorLut.from(bakeColorLutForRun(cache instanceof Entity ? cache.raw : cache, run, size));
  }

  static override from(raw: ColorLutRaw): ColorLut {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ColorLut(raw);
    if (wrapper instanceof ColorLut) return wrapper;
    throw new TypeError('Cannot create ColorLut: the entity already has a different wrapper');
  }

  get samples(): readonly number[] {
    return this.raw.samples;
  }

  set samples(value: readonly number[]) {
    this.raw.samples = value;
  }

  get size(): number {
    return this.raw.size;
  }

  set size(value: number) {
    this.raw.size = value;
  }

  /**
   * Trilinearly samples `lut` at normalized `(r, g, b)` (clamped to the cube) and writes the RGB result
   * into `out`. The CPU counterpart of the GPU's hardware-filtered 3D texture tap; used by the Canvas LUT
   * pass and by tests. Alias-safe with respect to `out`.
   */
  sample(out: [number, number, number], r: number, g: number, b: number): void {
    sampleColorLut(this.raw, out, r, g, b);
  }
}
