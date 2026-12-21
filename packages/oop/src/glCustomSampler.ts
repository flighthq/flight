import type {
  GlContext,
  GlCustomSampler as GlCustomSamplerRaw,
  GlCustomSamplerDescriptor as GlCustomSamplerDescriptorRaw,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import { createGlCustomSampler, destroyGlCustomSampler } from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlCustomSamplerDescriptor } from './glCustomSamplerDescriptor.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomSampler extends Entity {
  declare readonly raw: GlCustomSamplerRaw;

  constructor(raw: GlCustomSamplerRaw) {
    super(raw);
  }

  static createGlCustomSampler(
    state: GlRenderState | GlRenderStateRaw,
    descriptor: GlCustomSamplerDescriptor | Readonly<GlCustomSamplerDescriptorRaw>,
  ): GlCustomSampler | null {
    const raw = createGlCustomSampler(
      state instanceof Entity ? state.raw : state,
      descriptor instanceof Entity ? descriptor.raw : descriptor,
    );
    return raw === null || raw === undefined ? raw : GlCustomSampler.from(raw);
  }

  static override from(raw: GlCustomSamplerRaw): GlCustomSampler {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomSampler(raw);
    if (wrapper instanceof GlCustomSampler) return wrapper;
    throw new TypeError('Cannot create GlCustomSampler: the entity already has a different wrapper');
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get native(): WebGLSampler {
    return this.raw.native;
  }

  destroy(): void {
    destroyGlCustomSampler(this.raw);
  }
}
