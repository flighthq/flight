import type { RasterScaleMode } from '@flighthq/scene2d/contract';
import type { ShapeCommandToken, ShapeData as ShapeDataRaw } from '@flighthq/shape/contract';
import { createShapeData } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ShapeData extends Entity {
  declare readonly raw: ShapeDataRaw;

  constructor(raw: ShapeDataRaw = createShapeData()) {
    super(raw);
  }

  static create(): ShapeData {
    return new ShapeData(createShapeData());
  }

  static override from(raw: ShapeDataRaw): ShapeData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ShapeData(raw);
    if (wrapper instanceof ShapeData) return wrapper;
    throw new TypeError('Cannot create ShapeData: the entity already has a different wrapper');
  }

  get commands(): ShapeCommandToken[] {
    return this.raw.commands;
  }

  set commands(value: ShapeCommandToken[]) {
    this.raw.commands = value;
  }

  get rasterScale(): number {
    return this.raw.rasterScale;
  }

  set rasterScale(value: number) {
    this.raw.rasterScale = value;
  }

  get rasterScaleMode(): RasterScaleMode {
    return this.raw.rasterScaleMode;
  }

  set rasterScaleMode(value: RasterScaleMode) {
    this.raw.rasterScaleMode = value;
  }
}
