import type { RectangleLike } from '@flighthq/geometry/contract';
import type { Scale9Shape as Scale9ShapeRaw } from '@flighthq/shape/contract';
import { Scale9ShapeKind, createScale9Shape } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Rectangle } from './rectangle.ts';
import { Shape } from './shape.ts';

export class Scale9Shape extends Shape {
  static {
    registerEntityClass(Scale9ShapeKind, Scale9Shape);
  }

  declare readonly raw: Scale9ShapeRaw;

  constructor(raw: Scale9ShapeRaw) {
    super(raw);
  }

  static createScale9Shape(scale9Grid: Rectangle | Readonly<RectangleLike>): Scale9Shape {
    return new Scale9Shape(createScale9Shape(scale9Grid instanceof Entity ? scale9Grid.raw : scale9Grid));
  }

  static override from(raw: Scale9ShapeRaw): Scale9Shape {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Scale9Shape
        ? (new Class(raw) as Scale9Shape)
        : new Scale9Shape(raw);
    }
    if (wrapper instanceof Scale9Shape) return wrapper;
    throw new TypeError('Cannot create Scale9Shape: the entity already has a different wrapper');
  }

  get scale9Grid(): Readonly<RectangleLike> {
    return this.raw.data.scale9Grid;
  }
}
