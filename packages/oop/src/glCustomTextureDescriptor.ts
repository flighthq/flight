import type {
  GlCustomTexture as GlCustomTextureRaw,
  GlCustomTextureDescriptor as GlCustomTextureDescriptorRaw,
  GlCustomTextureDimension,
  GlCustomTextureExplanation,
  GlCustomTextureFormat,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import {
  createGlCustomTextureDescriptor,
  explainGlCustomTexture,
  getGlCustomTextureDescriptor,
} from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlCustomTexture } from './glCustomTexture.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomTextureDescriptor extends Entity {
  declare readonly raw: GlCustomTextureDescriptorRaw;

  constructor(raw: GlCustomTextureDescriptorRaw) {
    super(raw);
  }

  static create(
    dimension: GlCustomTextureDimension,
    format: GlCustomTextureFormat,
    width: number,
    height: number,
    depthOrArrayLayers: number,
    mipLevelCount: number,
  ): GlCustomTextureDescriptor {
    return new GlCustomTextureDescriptor(
      createGlCustomTextureDescriptor(dimension, format, width, height, depthOrArrayLayers, mipLevelCount),
    );
  }

  static override from(raw: GlCustomTextureDescriptorRaw): GlCustomTextureDescriptor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomTextureDescriptor(raw);
    if (wrapper instanceof GlCustomTextureDescriptor) return wrapper;
    throw new TypeError('Cannot create GlCustomTextureDescriptor: the entity already has a different wrapper');
  }

  static get(texture: GlCustomTexture | GlCustomTextureRaw): GlCustomTextureDescriptor {
    return GlCustomTextureDescriptor.from(
      getGlCustomTextureDescriptor(texture instanceof Entity ? texture.raw : texture),
    );
  }

  get depthOrArrayLayers(): number {
    return this.raw.depthOrArrayLayers;
  }

  set depthOrArrayLayers(value: number) {
    this.raw.depthOrArrayLayers = value;
  }

  get dimension(): GlCustomTextureDimension {
    return this.raw.dimension;
  }

  set dimension(value: GlCustomTextureDimension) {
    this.raw.dimension = value;
  }

  get format(): GlCustomTextureFormat {
    return this.raw.format;
  }

  set format(value: GlCustomTextureFormat) {
    this.raw.format = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get mipLevelCount(): number {
    return this.raw.mipLevelCount;
  }

  set mipLevelCount(value: number) {
    this.raw.mipLevelCount = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  explain(state: GlRenderState | GlRenderStateRaw): GlCustomTextureExplanation {
    return explainGlCustomTexture(state instanceof Entity ? state.raw : state, this.raw);
  }
}
