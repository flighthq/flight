import type {
  GlContext,
  GlCustomTexture as GlCustomTextureRaw,
  GlCustomTextureDescriptor as GlCustomTextureDescriptorRaw,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import {
  copyGlCustomTextureToTexture,
  createGlCustomTexture,
  destroyGlCustomTexture,
  generateGlCustomTextureMipmaps,
  getGlCustomTextureSampleCount,
  readGlCustomTexture,
  writeGlCustomTexture,
} from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlCustomTextureDescriptor } from './glCustomTextureDescriptor.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomTexture extends Entity {
  declare readonly raw: GlCustomTextureRaw;

  constructor(raw: GlCustomTextureRaw) {
    super(raw);
  }

  static createGlCustomTexture(
    state: GlRenderState | GlRenderStateRaw,
    descriptor: GlCustomTextureDescriptor | Readonly<GlCustomTextureDescriptorRaw>,
  ): GlCustomTexture | null {
    const raw = createGlCustomTexture(
      state instanceof Entity ? state.raw : state,
      descriptor instanceof Entity ? descriptor.raw : descriptor,
    );
    return raw === null || raw === undefined ? raw : GlCustomTexture.from(raw);
  }

  static override from(raw: GlCustomTextureRaw): GlCustomTexture {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomTexture(raw);
    if (wrapper instanceof GlCustomTexture) return wrapper;
    throw new TypeError('Cannot create GlCustomTexture: the entity already has a different wrapper');
  }

  get descriptor(): GlCustomTextureDescriptor {
    const raw = this.raw.descriptor;
    return GlCustomTextureDescriptor.from(raw);
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get native(): WebGLTexture | null {
    return this.raw.native;
  }

  get renderbuffer(): WebGLRenderbuffer | null {
    return this.raw.renderbuffer;
  }

  get sampleCount(): number {
    return this.raw.sampleCount;
  }

  copyToTexture(
    state: GlRenderState | GlRenderStateRaw,
    sourceMip: number,
    sourceX: number,
    sourceY: number,
    sourceZ: number,
    destination: GlCustomTexture | GlCustomTextureRaw,
    destinationMip: number,
    destinationX: number,
    destinationY: number,
    destinationZ: number,
    width: number,
    height: number,
    depthOrLayers: number,
  ): boolean {
    return copyGlCustomTextureToTexture(
      state instanceof Entity ? state.raw : state,
      this.raw,
      sourceMip,
      sourceX,
      sourceY,
      sourceZ,
      destination instanceof Entity ? destination.raw : destination,
      destinationMip,
      destinationX,
      destinationY,
      destinationZ,
      width,
      height,
      depthOrLayers,
    );
  }

  destroy(): void {
    destroyGlCustomTexture(this.raw);
  }

  generateMipmaps(state: GlRenderState | GlRenderStateRaw): boolean {
    return generateGlCustomTextureMipmaps(state instanceof Entity ? state.raw : state, this.raw);
  }

  getSampleCount(): number {
    return getGlCustomTextureSampleCount(this.raw);
  }

  read(
    state: GlRenderState | GlRenderStateRaw,
    mipLevel: number,
    x: number,
    y: number,
    z: number,
    width: number,
    height: number,
    depthOrLayers: number,
    out: Uint8Array,
  ): boolean {
    return readGlCustomTexture(
      state instanceof Entity ? state.raw : state,
      this.raw,
      mipLevel,
      x,
      y,
      z,
      width,
      height,
      depthOrLayers,
      out,
    );
  }

  write(
    state: GlRenderState | GlRenderStateRaw,
    mipLevel: number,
    origin: Readonly<[x: number, y: number, z: number]>,
    extent: Readonly<[width: number, height: number, depthOrLayers: number]>,
    bytes: Readonly<Uint8Array>,
  ): boolean {
    return writeGlCustomTexture(state instanceof Entity ? state.raw : state, this.raw, mipLevel, origin, extent, bytes);
  }
}
