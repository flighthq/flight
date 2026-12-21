import type { SurfaceFit as SurfaceFitRaw, SurfaceFitMode } from '@flighthq/surface/contract';
import { computeSurfaceFit, createSurfaceFit } from '@flighthq/surface/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SurfaceFit extends Entity {
  declare readonly raw: SurfaceFitRaw;

  constructor(raw: SurfaceFitRaw = createSurfaceFit()) {
    super(raw);
  }

  static create(): SurfaceFit {
    return new SurfaceFit(createSurfaceFit());
  }

  static override from(raw: SurfaceFitRaw): SurfaceFit {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SurfaceFit(raw);
    if (wrapper instanceof SurfaceFit) return wrapper;
    throw new TypeError('Cannot create SurfaceFit: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get scale(): number {
    return this.raw.scale;
  }

  set scale(value: number) {
    this.raw.scale = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  compute(
    contentWidth: number,
    contentHeight: number,
    containerWidth: number,
    containerHeight: number,
    mode: SurfaceFitMode,
  ): this {
    computeSurfaceFit(this.raw, contentWidth, contentHeight, containerWidth, containerHeight, mode);
    return this;
  }
}
