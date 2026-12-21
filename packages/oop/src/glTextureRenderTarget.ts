import type {
  GlCustomTexture as GlCustomTextureRaw,
  GlRenderState as GlRenderStateRaw,
  GlRenderTarget as GlRenderTargetRaw,
  GlTextureRenderTarget as GlTextureRenderTargetRaw,
} from '@flighthq/render-gl/contract';
import {
  destroyGlTextureRenderTarget,
  explainGlTextureRenderTarget,
  presentGlRenderTarget,
} from '@flighthq/render-gl/contract';
import type {
  RenderTargetAxes,
  RenderTargetDepth,
  RenderTargetExplanation,
  RenderTargetFormat,
} from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';
import { GlRenderTarget } from './glRenderTarget.ts';

export class GlTextureRenderTarget extends GlRenderTarget {
  declare readonly raw: GlTextureRenderTargetRaw;

  constructor(raw: GlTextureRenderTargetRaw) {
    super(raw);
  }

  static override from(raw: GlTextureRenderTargetRaw): GlTextureRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlTextureRenderTarget(raw);
    if (wrapper instanceof GlTextureRenderTarget) return wrapper;
    throw new TypeError('Cannot create GlTextureRenderTarget: the entity already has a different wrapper');
  }

  get callerAttachments(): GlCustomTextureRaw[] {
    return this.raw.callerAttachments;
  }

  set callerAttachments(value: GlCustomTextureRaw[]) {
    this.raw.callerAttachments = value;
  }

  get callerOwned(): boolean {
    return this.raw.callerOwned;
  }

  set callerOwned(value: boolean) {
    this.raw.callerOwned = value;
  }

  get colorFormats(): RenderTargetFormat[] {
    return this.raw.colorFormats;
  }

  set colorFormats(value: RenderTargetFormat[]) {
    this.raw.colorFormats = value;
  }

  get colorRenderbuffers(): WebGLRenderbuffer[] {
    return this.raw.colorRenderbuffers;
  }

  set colorRenderbuffers(value: WebGLRenderbuffer[]) {
    this.raw.colorRenderbuffers = value;
  }

  get depth(): RenderTargetDepth {
    return this.raw.depth;
  }

  set depth(value: RenderTargetDepth) {
    this.raw.depth = value;
  }

  get depthStencilRenderbuffer(): WebGLRenderbuffer | null {
    return this.raw.depthStencilRenderbuffer;
  }

  set depthStencilRenderbuffer(value: WebGLRenderbuffer | null) {
    this.raw.depthStencilRenderbuffer = value;
  }

  get depthTexture(): WebGLTexture | null {
    return this.raw.depthTexture;
  }

  set depthTexture(value: WebGLTexture | null) {
    this.raw.depthTexture = value;
  }

  get format(): RenderTargetFormat {
    return this.raw.format;
  }

  set format(value: RenderTargetFormat) {
    this.raw.format = value;
  }

  override get framebuffer(): WebGLFramebuffer {
    return this.raw.framebuffer;
  }

  override set framebuffer(value: WebGLFramebuffer) {
    this.raw.framebuffer = value;
  }

  get requestedAxes(): RenderTargetAxes {
    return this.raw.requestedAxes;
  }

  set requestedAxes(value: RenderTargetAxes) {
    this.raw.requestedAxes = value;
  }

  get resolveFramebuffer(): WebGLFramebuffer | null {
    return this.raw.resolveFramebuffer;
  }

  set resolveFramebuffer(value: WebGLFramebuffer | null) {
    this.raw.resolveFramebuffer = value;
  }

  get sampleCount(): number {
    return this.raw.sampleCount;
  }

  set sampleCount(value: number) {
    this.raw.sampleCount = value;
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

  /** Deletes the GL resources owned by `target`. The target object must not be used after this call. */
  destroy(): void {
    destroyGlTextureRenderTarget(this.raw);
  }

  explain(): RenderTargetExplanation {
    return explainGlTextureRenderTarget(this.raw);
  }

  present(state: GlRenderState | GlRenderStateRaw, dest?: GlRenderTarget | Readonly<GlRenderTargetRaw> | null): void {
    presentGlRenderTarget(
      state instanceof Entity ? state.raw : state,
      this.raw,
      dest instanceof Entity ? dest.raw : dest,
    );
  }
}
