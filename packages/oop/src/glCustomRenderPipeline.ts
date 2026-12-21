import type {
  GlCustomRenderPipeline as GlCustomRenderPipelineRaw,
  GlCustomRenderPipelineDescriptor as GlCustomRenderPipelineDescriptorRaw,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import { createGlCustomRenderPipeline, destroyGlCustomRenderPipeline } from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlCustomRenderPipelineDescriptor } from './glCustomRenderPipelineDescriptor.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomRenderPipeline extends Entity {
  declare readonly raw: GlCustomRenderPipelineRaw;

  constructor(raw: GlCustomRenderPipelineRaw) {
    super(raw);
  }

  static createGlCustomRenderPipeline(
    state: GlRenderState | GlRenderStateRaw,
    descriptor: GlCustomRenderPipelineDescriptor | Readonly<GlCustomRenderPipelineDescriptorRaw>,
  ): GlCustomRenderPipeline | null {
    const raw = createGlCustomRenderPipeline(
      state instanceof Entity ? state.raw : state,
      descriptor instanceof Entity ? descriptor.raw : descriptor,
    );
    return raw === null || raw === undefined ? raw : GlCustomRenderPipeline.from(raw);
  }

  static override from(raw: GlCustomRenderPipelineRaw): GlCustomRenderPipeline {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomRenderPipeline(raw);
    if (wrapper instanceof GlCustomRenderPipeline) return wrapper;
    throw new TypeError('Cannot create GlCustomRenderPipeline: the entity already has a different wrapper');
  }

  get descriptor(): GlCustomRenderPipelineDescriptor {
    const raw = this.raw.descriptor;
    return GlCustomRenderPipelineDescriptor.from(raw);
  }

  get samplerLocations(): readonly (readonly [location: WebGLUniformLocation, unit: number])[] {
    return this.raw.samplerLocations;
  }

  get uniformBlockIndices(): readonly (readonly [index: number, binding: number])[] {
    return this.raw.uniformBlockIndices;
  }

  destroy(): void {
    destroyGlCustomRenderPipeline(this.raw);
  }
}
