import type { Vector2 as Vector2Raw } from '@flighthq/geometry/contract';
import type { TextureUvTransform as TextureUvTransformRaw } from '@flighthq/texture/contract';
import { hasTextureUvTransform } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Vector2 } from './vector2.ts';

export class TextureUvTransform extends Entity {
  declare readonly raw: TextureUvTransformRaw;

  constructor(raw: TextureUvTransformRaw) {
    super(raw);
  }

  static override from(raw: TextureUvTransformRaw): TextureUvTransform {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureUvTransform(raw);
    if (wrapper instanceof TextureUvTransform) return wrapper;
    throw new TypeError('Cannot create TextureUvTransform: the entity already has a different wrapper');
  }

  get flipX(): boolean {
    return this.raw.flipX;
  }

  set flipX(value: boolean) {
    this.raw.flipX = value;
  }

  get flipY(): boolean {
    return this.raw.flipY;
  }

  set flipY(value: boolean) {
    this.raw.flipY = value;
  }

  get uvOffset(): Vector2 {
    const raw = this.raw.uvOffset;
    return Vector2.from(raw);
  }

  set uvOffset(value: Vector2 | Vector2Raw) {
    this.raw.uvOffset = value instanceof Entity ? value.raw : value;
  }

  get uvRotation(): number {
    return this.raw.uvRotation;
  }

  set uvRotation(value: number) {
    this.raw.uvRotation = value;
  }

  get uvScale(): Vector2 {
    const raw = this.raw.uvScale;
    return Vector2.from(raw);
  }

  set uvScale(value: Vector2 | Vector2Raw) {
    this.raw.uvScale = value instanceof Entity ? value.raw : value;
  }

  has(): boolean {
    return hasTextureUvTransform(this.raw);
  }
}
