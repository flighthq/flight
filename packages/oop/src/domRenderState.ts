import type { BlendMode } from '@flighthq/materials/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import type { DomRenderOptions, DomRenderState as DomRenderStateRaw } from '@flighthq/scene2d-dom/contract';
import { createDomRenderState } from '@flighthq/scene2d-dom/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { RenderState } from './renderState.ts';

export class DomRenderState extends RenderState {
  declare readonly raw: DomRenderStateRaw;

  constructor(raw: DomRenderStateRaw) {
    super(raw);
  }

  static create(element: HTMLElement, options?: Partial<DomRenderOptions>): DomRenderState {
    return new DomRenderState(createDomRenderState(element, options));
  }

  static override from(raw: DomRenderStateRaw): DomRenderState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DomRenderState(raw);
    if (wrapper instanceof DomRenderState) return wrapper;
    throw new TypeError('Cannot create DomRenderState: the entity already has a different wrapper');
  }

  get applyBlendMode(): ((element: HTMLElement, blendMode: BlendMode | null) => void) | null {
    return this.raw.applyBlendMode;
  }

  set applyBlendMode(value: ((element: HTMLElement, blendMode: BlendMode | null) => void) | null) {
    this.raw.applyBlendMode = value;
  }

  get domCssFilterResolver(): ((renderProxy: RenderProxy2D) => string | undefined) | null {
    return this.raw.domCssFilterResolver;
  }

  set domCssFilterResolver(value: ((renderProxy: RenderProxy2D) => string | undefined) | null) {
    this.raw.domCssFilterResolver = value;
  }

  get element(): HTMLElement {
    return this.raw.element;
  }
}
