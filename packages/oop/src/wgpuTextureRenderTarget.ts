import type {
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuTexture,
  WgpuTextureBindings,
  WgpuTextureFormat,
  WgpuTextureRenderTarget as WgpuTextureRenderTargetRaw,
  WgpuTextureView,
} from '@flighthq/render-wgpu/contract';
import {
  createWgpuTextureRenderTarget,
  destroyWgpuTextureRenderTarget,
  resizeWgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import type { RenderTargetColorSpace } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { WgpuRenderState } from './wgpuRenderState.ts';

export class WgpuTextureRenderTarget extends Entity {
  declare readonly raw: WgpuTextureRenderTargetRaw;

  constructor(raw: WgpuTextureRenderTargetRaw) {
    super(raw);
  }

  static create(
    state: WgpuRenderState | WgpuRenderStateRaw,
    width: number,
    height: number,
    format?: WgpuTextureFormat,
    colorSpace?: RenderTargetColorSpace,
    sampleCount?: number,
  ): WgpuTextureRenderTarget {
    return new WgpuTextureRenderTarget(
      createWgpuTextureRenderTarget(
        state instanceof Entity ? state.raw : state,
        width,
        height,
        format,
        colorSpace,
        sampleCount,
      ),
    );
  }

  static override from(raw: WgpuTextureRenderTargetRaw): WgpuTextureRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuTextureRenderTarget(raw);
    if (wrapper instanceof WgpuTextureRenderTarget) return wrapper;
    throw new TypeError('Cannot create WgpuTextureRenderTarget: the entity already has a different wrapper');
  }

  get bindings(): WgpuTextureBindings {
    return this.raw.bindings;
  }

  set bindings(value: WgpuTextureBindings) {
    this.raw.bindings = value;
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

  get context(): null {
    return this.raw.context;
  }

  set context(value: null) {
    this.raw.context = value;
  }

  get depthStencilTexture(): WgpuTexture {
    return this.raw.depthStencilTexture;
  }

  set depthStencilTexture(value: WgpuTexture) {
    this.raw.depthStencilTexture = value;
  }

  get depthStencilView(): WgpuTextureView {
    return this.raw.depthStencilView;
  }

  set depthStencilView(value: WgpuTextureView) {
    this.raw.depthStencilView = value;
  }

  get format(): WgpuTextureFormat {
    return this.raw.format;
  }

  set format(value: WgpuTextureFormat) {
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

  get sampleCount(): number {
    return this.raw.sampleCount;
  }

  set sampleCount(value: number) {
    this.raw.sampleCount = value;
  }

  get texture(): WgpuTexture {
    return this.raw.texture;
  }

  set texture(value: WgpuTexture) {
    this.raw.texture = value;
  }

  get view(): WgpuTextureView {
    return this.raw.view;
  }

  set view(value: WgpuTextureView) {
    this.raw.view = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  destroy(): void {
    destroyWgpuTextureRenderTarget(this.raw);
  }

  resize(state: WgpuRenderState | WgpuRenderStateRaw, width: number, height: number, sampleCount?: number): void {
    resizeWgpuTextureRenderTarget(state instanceof Entity ? state.raw : state, this.raw, width, height, sampleCount);
  }
}
