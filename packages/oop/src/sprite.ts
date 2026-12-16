import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { Sprite as SpriteRaw, SpriteData } from '@flighthq/scene2d/contract';
import { SpriteKind, cloneSprite, computeSpriteLocalBoundsRectangle, createSprite } from '@flighthq/scene2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';

export class Sprite extends Node2D {
  static {
    registerEntityClass(SpriteKind, Sprite);
  }

  declare readonly raw: SpriteRaw;

  constructor(raw: SpriteRaw = createSprite()) {
    super(raw);
  }

  static override create(): Sprite {
    return new Sprite(createSprite());
  }

  static override from(raw: SpriteRaw): Sprite {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Sprite ? (new Class(raw) as Sprite) : new Sprite(raw);
    }
    if (wrapper instanceof Sprite) return wrapper;
    throw new TypeError('Cannot create Sprite: the entity already has a different wrapper');
  }

  override get data(): SpriteData {
    return this.raw.data;
  }

  override set data(value: SpriteData) {
    this.raw.data = value;
  }

  get texture(): SpriteRaw['data']['texture'] {
    return this.raw.data.texture;
  }

  set texture(value: SpriteRaw['data']['texture']) {
    this.raw.data.texture = value;
  }

  clone(): Sprite {
    return Sprite.from(cloneSprite(this.raw));
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeSpriteLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }
}
