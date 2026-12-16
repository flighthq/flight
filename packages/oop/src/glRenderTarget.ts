import type { GlContext, GlRenderTarget as GlRenderTargetRaw } from '@flighthq/render-gl/contract';
import { clearGlRenderTarget, clearGlRenderTargetAttachments } from '@flighthq/render-gl/contract';
import type { RenderTargetClear, RenderTargetColorSpace } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GlRenderTarget extends Entity {
  declare readonly raw: GlRenderTargetRaw;

  constructor(raw: GlRenderTargetRaw) {
    super(raw);
  }

  static override from(raw: GlRenderTargetRaw): GlRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlRenderTarget(raw);
    if (wrapper instanceof GlRenderTarget) return wrapper;
    throw new TypeError('Cannot create GlRenderTarget: the entity already has a different wrapper');
  }

  get colorAttachments(): number {
    return this.raw.colorAttachments;
  }

  set colorAttachments(value: number) {
    this.raw.colorAttachments = value;
  }

  get colorSpace(): RenderTargetColorSpace {
    return this.raw.colorSpace;
  }

  set colorSpace(value: RenderTargetColorSpace) {
    this.raw.colorSpace = value;
  }

  get framebuffer(): WebGLFramebuffer | null {
    return this.raw.framebuffer;
  }

  set framebuffer(value: WebGLFramebuffer | null) {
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

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  clear(clear: Readonly<RenderTargetClear>): void {
    clearGlRenderTarget(this.raw, clear);
  }

  clearAttachments(clear: Readonly<RenderTargetClear>): void {
    clearGlRenderTargetAttachments(this.raw, clear);
  }
}
