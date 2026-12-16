import type { LogState as LogStateRaw } from '@flighthq/log/contract';
import type { BlendMode } from '@flighthq/materials/contract';
import type {
  GlContext,
  GlContextState,
  GlRenderPass as GlRenderPassRaw,
  GlRenderRegistries,
  GlRenderState as GlRenderStateRaw,
  GlRenderStateOptions,
  GlRenderTextureExplanation,
  GlRenderTexturePool as GlRenderTexturePoolRaw,
} from '@flighthq/render-gl/contract';
import {
  acquireGlRenderTexture,
  clearGlRenderTexture,
  createGlRenderState,
  destroyGlRenderState,
  destroyGlRenderTexture,
  enableGlRenderStateGuards,
  enableGlRenderTextureGuards,
  explainGlRenderTexture,
  isGlRenderTargetFormatSupported,
  popGlRenderState,
  pushGlRenderState,
  registerGlRenderTextureResolver,
  releaseGlRenderTexture,
  renderIntoGlRenderTexture,
  withGlRenderState,
  withGlRenderTextures,
} from '@flighthq/render-gl/contract';
import type {
  RenderTargetClear,
  RenderTargetDescriptor,
  RenderTargetFormat,
  RenderTexture,
} from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderTexturePool } from './glRenderTexturePool.ts';
import type { LogState } from './logState.ts';
import { RenderState } from './renderState.ts';

export class GlRenderState extends RenderState {
  declare readonly raw: GlRenderStateRaw;

  constructor(raw: GlRenderStateRaw) {
    super(raw);
  }

  static create(gl: GlContext, options?: Readonly<GlRenderStateOptions>): GlRenderState {
    return new GlRenderState(createGlRenderState(gl, options));
  }

  static override from(raw: GlRenderStateRaw): GlRenderState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlRenderState(raw);
    if (wrapper instanceof GlRenderState) return wrapper;
    throw new TypeError('Cannot create GlRenderState: the entity already has a different wrapper');
  }

  get applyBlendMode(): ((state: GlRenderStateRaw, blendMode: BlendMode | null) => void) | null {
    return this.raw.applyBlendMode;
  }

  set applyBlendMode(value: ((state: GlRenderStateRaw, blendMode: BlendMode | null) => void) | null) {
    this.raw.applyBlendMode = value;
  }

  get contextState(): GlContextState {
    return this.raw.contextState;
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get registries(): Readonly<GlRenderRegistries> {
    return this.raw.registries;
  }

  acquireTexture(
    pool: GlRenderTexturePool | GlRenderTexturePoolRaw,
    descriptor: Readonly<RenderTargetDescriptor>,
  ): RenderTexture {
    return acquireGlRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, descriptor);
  }

  /** Clears a RenderTexture to transparent, publishes it as ready, and restores the caller's GL state. */
  clearTexture(renderTexture: RenderTexture): void {
    clearGlRenderTexture(this.raw, renderTexture);
  }

  override destroy(): void {
    destroyGlRenderState(this.raw);
  }

  destroyTexture(renderTexture: Readonly<RenderTexture>): void {
    destroyGlRenderTexture(this.raw, renderTexture);
  }

  enableGuards(logState: LogState | LogStateRaw | null): void {
    enableGlRenderStateGuards(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  enableTextureGuards(logState: LogState | LogStateRaw | null): void {
    enableGlRenderTextureGuards(this.raw, logState instanceof Entity ? logState.raw : logState);
  }

  explainTexture(renderTexture: Readonly<RenderTexture>): GlRenderTextureExplanation {
    return explainGlRenderTexture(this.raw, renderTexture);
  }

  isTargetFormatSupported(format: RenderTargetFormat): boolean {
    return isGlRenderTargetFormatSupported(this.raw, format);
  }

  pop(): void {
    popGlRenderState(this.raw);
  }

  push(): void {
    pushGlRenderState(this.raw);
  }

  registerTextureResolver(): void {
    registerGlRenderTextureResolver(this.raw);
  }

  releaseTexture(pool: GlRenderTexturePool | GlRenderTexturePoolRaw, renderTexture: RenderTexture): void {
    releaseGlRenderTexture(this.raw, pool instanceof Entity ? pool.raw : pool, renderTexture);
  }

  /**
   * Clears and populates a render texture's hidden GL target. The callback may issue any GL-backed
   * rendering commands; framebuffer and fixed-function state are restored even when it throws.
   */
  renderIntoTexture(
    renderTexture: RenderTexture,
    callback: (pass: GlRenderPassRaw) => void,
    clear: Readonly<RenderTargetClear>,
  ): void {
    renderIntoGlRenderTexture(this.raw, renderTexture, callback, clear);
  }

  with<T>(callback: () => T): T {
    return withGlRenderState(this.raw, callback);
  }

  withTextures<T>(
    pool: GlRenderTexturePool | GlRenderTexturePoolRaw,
    descriptors: ReadonlyArray<Readonly<RenderTargetDescriptor>>,
    callback: (textures: ReadonlyArray<RenderTexture>) => T,
  ): T {
    return withGlRenderTextures(this.raw, pool instanceof Entity ? pool.raw : pool, descriptors, callback);
  }
}
