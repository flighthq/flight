import type {
  GlContext,
  GlCubeRenderTarget as GlCubeRenderTargetRaw,
  GlCubeRenderTargetOptions,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import { createGlCubeRenderTarget, destroyGlCubeRenderTarget } from '@flighthq/render-gl/contract';
import type { RenderTargetColorSpace } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCubeRenderTarget extends Entity {
  declare readonly raw: GlCubeRenderTargetRaw;

  constructor(raw: GlCubeRenderTargetRaw) {
    super(raw);
  }

  static create(
    state: GlRenderState | GlRenderStateRaw,
    size: number,
    options?: Readonly<GlCubeRenderTargetOptions>,
  ): GlCubeRenderTarget {
    return new GlCubeRenderTarget(createGlCubeRenderTarget(state instanceof Entity ? state.raw : state, size, options));
  }

  static override from(raw: GlCubeRenderTargetRaw): GlCubeRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCubeRenderTarget(raw);
    if (wrapper instanceof GlCubeRenderTarget) return wrapper;
    throw new TypeError('Cannot create GlCubeRenderTarget: the entity already has a different wrapper');
  }

  get colorSpace(): RenderTargetColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: RenderTargetColorSpace) {
    this.raw.colorSpace = value;
  }

  get depthStencilRenderbuffer(): WebGLRenderbuffer | null {
    return this.raw.depthStencilRenderbuffer;
  }

  set depthStencilRenderbuffer(value: WebGLRenderbuffer | null) {
    this.raw.depthStencilRenderbuffer = value;
  }

  get framebuffer(): WebGLFramebuffer {
    return this.raw.framebuffer;
  }

  set framebuffer(value: WebGLFramebuffer) {
    this.raw.framebuffer = value;
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get size(): number {
    return this.raw.size;
  }

  set size(value: number) {
    this.raw.size = value;
  }

  get texture(): WebGLTexture {
    return this.raw.texture;
  }

  set texture(value: WebGLTexture) {
    this.raw.texture = value;
  }

  get textures(): WebGLTexture[] {
    return this.raw.textures;
  }

  set textures(value: WebGLTexture[]) {
    this.raw.textures = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  destroy(): void {
    destroyGlCubeRenderTarget(this.raw);
  }
}
