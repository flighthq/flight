import type { RectangleLike } from '@flighthq/geometry/contract';
import type { Scale9ShapeData as Scale9ShapeDataRaw } from '@flighthq/shape/contract';
import { createScale9ShapeData } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Rectangle } from './rectangle.ts';
import { ShapeData } from './shapeData.ts';

export class Scale9ShapeData extends ShapeData {
  declare readonly raw: Scale9ShapeDataRaw;

  constructor(raw: Scale9ShapeDataRaw) {
    super(raw);
  }

  static createScale9ShapeData(scale9Grid: Rectangle | Readonly<RectangleLike>): Scale9ShapeData {
    return new Scale9ShapeData(createScale9ShapeData(scale9Grid instanceof Entity ? scale9Grid.raw : scale9Grid));
  }

  static override from(raw: Scale9ShapeDataRaw): Scale9ShapeData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scale9ShapeData(raw);
    if (wrapper instanceof Scale9ShapeData) return wrapper;
    throw new TypeError('Cannot create Scale9ShapeData: the entity already has a different wrapper');
  }

  get scale9Grid(): Readonly<RectangleLike> {
    return this.raw.scale9Grid;
  }
}
