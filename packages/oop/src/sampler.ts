import type { Sampler as SamplerRaw, SamplerLike, TextureFilter, TextureWrap } from '@flighthq/texture/contract';
import {
  cloneSampler,
  copySampler,
  createAnisotropicSampler,
  createClampLinearSampler,
  createPixelArtSampler,
  createSampler,
  createTilingSampler,
} from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Sampler extends Entity {
  declare readonly raw: SamplerRaw;

  constructor(raw: SamplerRaw = createSampler()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<SamplerLike>>): Sampler {
    return new Sampler(createSampler(opts));
  }

  static createAnisotropic(level: number): Sampler {
    return Sampler.from(createAnisotropicSampler(level));
  }

  static createClampLinear(): Sampler {
    return Sampler.from(createClampLinearSampler());
  }

  static createPixelArt(): Sampler {
    return Sampler.from(createPixelArtSampler());
  }

  static createTiling(): Sampler {
    return Sampler.from(createTilingSampler());
  }

  static override from(raw: SamplerRaw): Sampler {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Sampler(raw);
    if (wrapper instanceof Sampler) return wrapper;
    throw new TypeError('Cannot create Sampler: the entity already has a different wrapper');
  }

  get anisotropy(): number {
    return this.raw.anisotropy;
  }

  set anisotropy(value: number) {
    this.raw.anisotropy = value;
  }

  get magFilter(): TextureFilter {
    return this.raw.magFilter;
  }

  set magFilter(value: TextureFilter) {
    this.raw.magFilter = value;
  }

  get minFilter(): TextureFilter {
    return this.raw.minFilter;
  }

  set minFilter(value: TextureFilter) {
    this.raw.minFilter = value;
  }

  get mipmaps(): boolean {
    return this.raw.mipmaps;
  }

  set mipmaps(value: boolean) {
    this.raw.mipmaps = value;
  }

  get wrapU(): TextureWrap {
    return this.raw.wrapU;
  }

  set wrapU(value: TextureWrap) {
    this.raw.wrapU = value;
  }

  get wrapV(): TextureWrap {
    return this.raw.wrapV;
  }

  set wrapV(value: TextureWrap) {
    this.raw.wrapV = value;
  }

  clone(): Sampler {
    return Sampler.from(cloneSampler(this.raw));
  }

  copy(out: Sampler = this): Sampler {
    copySampler(out.raw, this.raw);
    return out;
  }
}
