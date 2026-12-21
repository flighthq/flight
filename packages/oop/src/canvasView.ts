import type { CanvasRenderStateOptions, CanvasView as CanvasViewRaw } from '@flighthq/scene2d-canvas/contract';
import { createCanvasView, destroyCanvasView, resizeCanvasView } from '@flighthq/scene2d-canvas/contract';
import type { CanvasSurface, HostCanvasCapability, HostSurfaceResizeCapability } from '@flighthq/surface/contract';

import { CanvasRenderState } from './canvasRenderState.ts';
import { CanvasScreenRenderTarget } from './canvasScreenRenderTarget.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { Matrix } from './matrix.ts';

export class CanvasView extends Entity {
  declare readonly raw: CanvasViewRaw;

  constructor(raw: CanvasViewRaw) {
    super(raw);
  }

  /**
   * Creates a canvas of width x height logical units at pixelRatio, the render state that draws into it
   * and its screen target (see CanvasView). options configures the state, the complete standard 2D
   * preset by default; its canvasHost and pixelRatio are taken from the arguments. Writes no CSS.
   *
   *   const view = createCanvasView(webHostCanvas, 480, 320, window.devicePixelRatio);
   *   setSurfaceDisplaySize(webHostSurfaceDisplay, view.surface, view.width, view.height);
   *   // each frame:
   *   prepareScene2DRender(view.state, root);
   *   const pass = beginCanvasRenderPass(view.state, view.screen, clear);
   *   renderCanvasScene2D(pass, root, view.renderTransform);
   *   endCanvasRenderPass(pass);
   */
  static create(
    canvasHost: Readonly<HostCanvasCapability>,
    width: number,
    height: number,
    pixelRatio?: number,
    options?: Readonly<CanvasRenderStateOptions>,
  ): CanvasView {
    return new CanvasView(createCanvasView(canvasHost, width, height, pixelRatio, options));
  }

  static override from(raw: CanvasViewRaw): CanvasView {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasView(raw);
    if (wrapper instanceof CanvasView) return wrapper;
    throw new TypeError('Cannot create CanvasView: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get pixelRatio(): number {
    return this.raw.pixelRatio;
  }

  set pixelRatio(value: number) {
    this.raw.pixelRatio = value;
  }

  get renderTransform(): Matrix {
    const raw = this.raw.renderTransform;
    return Matrix.from(raw);
  }

  get screen(): CanvasScreenRenderTarget {
    const raw = this.raw.screen;
    return CanvasScreenRenderTarget.from(raw);
  }

  get state(): CanvasRenderState {
    const raw = this.raw.state;
    return CanvasRenderState.from(raw);
  }

  get surface(): CanvasSurface {
    return this.raw.surface;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  destroy(canvasHost: Readonly<HostCanvasCapability>): void {
    destroyCanvasView(this.raw, canvasHost);
  }

  /**
   * Restates the view's logical size and pixel ratio: resizes the backing store through surfaceResize
   * when its rounded-up pixel size changes, and updates the screen target, the state's pixel ratio and
   * renderTransform. Called by the caller, typically on a window resize or ratio change; nothing listens
   * on its own. Writes no CSS.
   */
  resize(
    surfaceResize: Readonly<HostSurfaceResizeCapability>,
    width: number,
    height: number,
    pixelRatio: number,
  ): void {
    resizeCanvasView(this.raw, surfaceResize, width, height, pixelRatio);
  }
}
