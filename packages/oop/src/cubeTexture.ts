import type { Vector2 as Vector2Raw } from '@flighthq/geometry/contract';
import type {
  CreateCubeTextureOptions,
  CubeTexture as CubeTextureRaw,
  Sampler as SamplerRaw,
  TextureColorSpace,
  TextureSource as TextureSourceRaw,
  TextureSourceCubeFaces,
} from '@flighthq/texture/contract';
import {
  cloneCubeTexture,
  copyCubeTexture,
  createCubeTexture,
  getCubeTextureFaceSize,
  isCubeTextureComplete,
  setCubeTextureFace,
} from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Sampler } from './sampler.ts';
import type { TextureSource } from './textureSource.ts';
import { Vector2 } from './vector2.ts';

export class CubeTexture extends Entity {
  declare readonly raw: CubeTextureRaw;

  constructor(raw: CubeTextureRaw = createCubeTexture()) {
    super(raw);
  }

  static create(opts?: Readonly<CreateCubeTextureOptions>): CubeTexture {
    return new CubeTexture(createCubeTexture(opts));
  }

  static override from(raw: CubeTextureRaw): CubeTexture {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CubeTexture(raw);
    if (wrapper instanceof CubeTexture) return wrapper;
    throw new TypeError('Cannot create CubeTexture: the entity already has a different wrapper');
  }

  get colorSpace(): TextureColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: TextureColorSpace) {
    this.raw.colorSpace = value;
  }

  get dimension(): 'cube' {
    return this.raw.dimension;
  }

  get faceSize(): number {
    return getCubeTextureFaceSize(this.raw);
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

  get sampler(): Sampler {
    const raw = this.raw.sampler;
    return Sampler.from(raw);
  }

  set sampler(value: Sampler | SamplerRaw) {
    this.raw.sampler = value instanceof Entity ? value.raw : value;
  }

  get sources(): TextureSourceCubeFaces {
    return this.raw.sources;
  }

  set sources(value: TextureSourceCubeFaces) {
    this.raw.sources = value;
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

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
  }

  clone(): CubeTexture {
    return CubeTexture.from(cloneCubeTexture(this.raw));
  }

  copy(out: CubeTexture = this): CubeTexture {
    copyCubeTexture(out.raw, this.raw);
    return out;
  }

  isComplete(): boolean {
    return isCubeTextureComplete(this.raw);
  }

  setFace(faceIndex: number, source: TextureSource | TextureSourceRaw | null): void {
    setCubeTextureFace(this.raw, faceIndex, source instanceof Entity ? source.raw : source);
  }
}
