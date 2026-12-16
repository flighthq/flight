import type { CanvasScreenRenderTarget as CanvasScreenRenderTargetRaw } from '@flighthq/scene2d-canvas/contract';
import { createCanvasScreenRenderTarget, disposeCanvasScreenRenderTarget } from '@flighthq/scene2d-canvas/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasScreenRenderTarget extends Entity {
  declare readonly raw: CanvasScreenRenderTargetRaw;

  constructor(raw: CanvasScreenRenderTargetRaw) {
    super(raw);
  }

  static create(surface: CanvasSurface): CanvasScreenRenderTarget {
    return new CanvasScreenRenderTarget(createCanvasScreenRenderTarget(surface));
  }

  static override from(raw: CanvasScreenRenderTargetRaw): CanvasScreenRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasScreenRenderTarget(raw);
    if (wrapper instanceof CanvasScreenRenderTarget) return wrapper;
    throw new TypeError('Cannot create CanvasScreenRenderTarget: the entity already has a different wrapper');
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

  get surfaceOwnership(): 'caller' {
    return this.raw.surfaceOwnership;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  dispose(): void {
    disposeCanvasScreenRenderTarget(this.raw);
  }
}
