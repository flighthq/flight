import type { RectangleLike } from '@flighthq/geometry/contract';
import type { Scale9Sprite as Scale9SpriteRaw, Scale9SpriteData } from '@flighthq/scene2d/contract';
import { Scale9SpriteKind, createScale9Sprite } from '@flighthq/scene2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Rectangle } from './rectangle.ts';
import { Sprite } from './sprite.ts';

export class Scale9Sprite extends Sprite {
  static {
    registerEntityClass(Scale9SpriteKind, Scale9Sprite);
  }

  declare readonly raw: Scale9SpriteRaw;

  constructor(raw: Scale9SpriteRaw) {
    super(raw);
  }

  static createScale9Sprite(scale9Grid: Rectangle | Readonly<RectangleLike>): Scale9Sprite {
    return new Scale9Sprite(createScale9Sprite(scale9Grid instanceof Entity ? scale9Grid.raw : scale9Grid));
  }

  static override from(raw: Scale9SpriteRaw): Scale9Sprite {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Scale9Sprite
        ? (new Class(raw) as Scale9Sprite)
        : new Scale9Sprite(raw);
    }
    if (wrapper instanceof Scale9Sprite) return wrapper;
    throw new TypeError('Cannot create Scale9Sprite: the entity already has a different wrapper');
  }

  override get data(): Scale9SpriteData {
    return this.raw.data;
  }

  override set data(value: Scale9SpriteData) {
    this.raw.data = value;
  }

  get scale9Grid(): Readonly<RectangleLike> {
    return this.raw.data.scale9Grid;
  }
}
