import type {
  GlContext,
  GlRenderStateOptions,
  GlRenderViewResources as GlRenderViewResourcesRaw,
} from '@flighthq/render-gl/contract';
import {
  createGlRenderViewResources,
  destroyGlRenderViewResources,
  resizeGlRenderViewResources,
} from '@flighthq/render-gl/contract';
import type { RenderViewTargetOptions } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlRenderState } from './glRenderState.ts';
import { GlTextureRenderTarget } from './glTextureRenderTarget.ts';
import { Viewport } from './viewport.ts';

export class GlRenderViewResources extends Entity {
  declare readonly raw: GlRenderViewResourcesRaw;

  constructor(raw: GlRenderViewResourcesRaw) {
    super(raw);
  }

  static create(
    context: GlContext,
    width: number,
    height: number,
    devicePixelRatio: number,
    options?: Readonly<GlRenderStateOptions>,
    target?: Readonly<RenderViewTargetOptions>,
  ): GlRenderViewResources {
    return new GlRenderViewResources(
      createGlRenderViewResources(context, width, height, devicePixelRatio, options, target),
    );
  }

  static override from(raw: GlRenderViewResourcesRaw): GlRenderViewResources {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlRenderViewResources(raw);
    if (wrapper instanceof GlRenderViewResources) return wrapper;
    throw new TypeError('Cannot create GlRenderViewResources: the entity already has a different wrapper');
  }

  get renderState(): GlRenderState {
    const raw = this.raw.renderState;
    return GlRenderState.from(raw);
  }

  get renderTarget(): GlTextureRenderTarget {
    const raw = this.raw.renderTarget;
    return GlTextureRenderTarget.from(raw);
  }

  get viewport(): Viewport {
    const raw = this.raw.viewport;
    return Viewport.from(raw);
  }

  destroy(): void {
    destroyGlRenderViewResources(this.raw);
  }

  resize(width: number, height: number): void {
    resizeGlRenderViewResources(this.raw, width, height);
  }
}
