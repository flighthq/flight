import type {
  RenderState as RenderStateRaw,
  RenderTargetDimensions,
  RenderView as RenderViewRaw,
  RenderViewResize,
} from '@flighthq/render/contract';
import { createRenderView, resizeRenderView } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Viewport } from './viewport.ts';

export class RenderView extends Entity {
  declare readonly raw: RenderViewRaw<any, any>;

  constructor(raw: RenderViewRaw<any, any>) {
    super(raw);
  }

  static create<State extends RenderStateRaw, Target extends RenderTargetDimensions>(
    renderState: State,
    renderTarget: Target,
    viewport: RenderViewRaw<State, Target>['viewport'],
  ): RenderView {
    return new RenderView(createRenderView(renderState, renderTarget, viewport));
  }

  static override from(raw: RenderViewRaw<any, any>): RenderView {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RenderView(raw);
    if (wrapper instanceof RenderView) return wrapper;
    throw new TypeError('Cannot create RenderView: the entity already has a different wrapper');
  }

  get renderState(): RenderViewRaw<any, any>['renderState'] {
    return this.raw.renderState;
  }

  get renderTarget(): RenderViewRaw<any, any>['renderTarget'] {
    return this.raw.renderTarget;
  }

  get viewport(): Viewport {
    const raw = this.raw.viewport;
    return Viewport.from(raw);
  }

  resize(
    logicalWidth: number,
    logicalHeight: number,
    devicePixelRatio: number,
    resize: RenderViewResize<any, any>,
  ): void {
    resizeRenderView(this.raw, logicalWidth, logicalHeight, devicePixelRatio, resize);
  }
}
