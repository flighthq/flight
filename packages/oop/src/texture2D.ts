import type {
  CreateTexture2DOptions,
  Sampler as SamplerRaw,
  Texture2D as Texture2DRaw,
  TextureColorSpace,
  TextureSource as TextureSourceRaw,
} from '@flighthq/texture/contract';
import { createTexture2D } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Sampler } from './sampler.ts';
import { TextureSource } from './textureSource.ts';
import { TextureUvTransform } from './textureUvTransform.ts';

export class Texture2D extends TextureUvTransform {
  declare readonly raw: Texture2DRaw;

  constructor(raw: Texture2DRaw = createTexture2D()) {
    super(raw);
  }

  static create(opts?: Readonly<CreateTexture2DOptions>): Texture2D {
    return new Texture2D(createTexture2D(opts));
  }

  static override from(raw: Texture2DRaw): Texture2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Texture2D(raw);
    if (wrapper instanceof Texture2D) return wrapper;
    throw new TypeError('Cannot create Texture2D: the entity already has a different wrapper');
  }

  get colorSpace(): TextureColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: TextureColorSpace) {
    this.raw.colorSpace = value;
  }

  get dimension(): '2d' {
    return this.raw.dimension;
  }

  get sampler(): Sampler {
    const raw = this.raw.sampler;
    return Sampler.from(raw);
  }

  set sampler(value: Sampler | SamplerRaw) {
    this.raw.sampler = value instanceof Entity ? value.raw : value;
  }

  get source(): TextureSource | null {
    const raw = this.raw.source;
    return raw === null || raw === undefined ? raw : TextureSource.from(raw);
  }

  set source(value: TextureSource | TextureSourceRaw | null) {
    this.raw.source = value instanceof Entity ? value.raw : value;
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }
}
