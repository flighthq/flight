import type { GlContext, GlScreenRenderTarget as GlScreenRenderTargetRaw } from '@flighthq/render-gl/contract';
import { createGlScreenRenderTarget } from '@flighthq/render-gl/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { GlRenderTarget } from './glRenderTarget.ts';

export class GlScreenRenderTarget extends GlRenderTarget {
  declare readonly raw: GlScreenRenderTargetRaw;

  constructor(raw: GlScreenRenderTargetRaw) {
    super(raw);
  }

  static create(gl: GlContext): GlScreenRenderTarget {
    return new GlScreenRenderTarget(createGlScreenRenderTarget(gl));
  }

  static override from(raw: GlScreenRenderTargetRaw): GlScreenRenderTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlScreenRenderTarget(raw);
    if (wrapper instanceof GlScreenRenderTarget) return wrapper;
    throw new TypeError('Cannot create GlScreenRenderTarget: the entity already has a different wrapper');
  }

  override get framebuffer(): null {
    return this.raw.framebuffer;
  }

  override set framebuffer(value: null) {
    this.raw.framebuffer = value;
  }
}
