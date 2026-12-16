import type {
  AlphaType,
  TextureLike,
  TextureSource as TextureSourceRaw,
  TextureSourceKind,
} from '@flighthq/texture/contract';
import { getTextureSource } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class TextureSource extends Entity {
  declare readonly raw: TextureSourceRaw;

  constructor(raw: TextureSourceRaw) {
    super(raw);
  }

  static override from(raw: TextureSourceRaw): TextureSource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TextureSource
        ? (new Class(raw) as TextureSource)
        : new TextureSource(raw);
    }
    if (wrapper instanceof TextureSource) return wrapper;
    throw new TypeError('Cannot create TextureSource: the entity already has a different wrapper');
  }

  static get(texture: Readonly<TextureLike>): TextureSource | null {
    const raw = getTextureSource(texture);
    return raw === null || raw === undefined ? raw : TextureSource.from(raw);
  }

  get alphaType(): AlphaType {
    return this.raw.alphaType;
  }

  set alphaType(value: AlphaType) {
    this.raw.alphaType = value;
  }

  get gamut(): 'srgb' | 'display-p3' {
    return this.raw.gamut;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get kind(): TextureSourceKind {
    return this.raw.kind;
  }

  set kind(value: TextureSourceKind) {
    this.raw.kind = value;
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }
}
