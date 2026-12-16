import type { CanvasTextureRenderTarget as CanvasTextureRenderTargetRaw } from '@flighthq/scene2d-canvas/contract';
import {
  createCanvasTextureRenderTarget,
  destroyCanvasTextureRenderTarget,
  resizeCanvasTextureRenderTarget,
} from '@flighthq/scene2d-canvas/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasTextureRenderTarget extends Entity {
  declare readonly raw: CanvasTextureRenderTargetRaw;

  constructor(raw: CanvasTextureRenderTargetRaw) {
    super(raw);
  }

  static create(canvasHost: Readonly<HostCanvasCapability>, width: number, height: number): CanvasTextureRenderTarget {
    return new CanvasTextureRenderTarget(createCanvasTextureRenderTarget(canvasHost, width, height));
  }

  static override from(raw: CanvasTextureRenderTargetRaw): CanvasTextureRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasTextureRenderTarget(raw);
    if (wrapper instanceof CanvasTextureRenderTarget) return wrapper;
    throw new TypeError('Cannot create CanvasTextureRenderTarget: the entity already has a different wrapper');
  }

  get canvas(): HTMLCanvasElement {
    return this.raw.canvas;
  }

  set canvas(value: HTMLCanvasElement) {
    this.raw.canvas = value;
  }

  get colorAttachments(): number {
    return this.raw.colorAttachments;
  }

  set colorAttachments(value: number) {
    this.raw.colorAttachments = value;
  }

  get context(): CanvasRenderingContext2D {
    return this.raw.context;
  }

  set context(value: CanvasRenderingContext2D) {
    this.raw.context = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get surface(): CanvasSurface {
    return this.raw.surface;
  }

  get surfaceOwnership(): 'flight' {
    return this.raw.surfaceOwnership;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  destroy(): void {
    destroyCanvasTextureRenderTarget(this.raw);
  }

  resize(width: number, height: number): void {
    resizeCanvasTextureRenderTarget(this.raw, width, height);
  }
}
