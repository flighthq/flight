import type {
  GlContext,
  GlCustomShaderProgram as GlCustomShaderProgramRaw,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import { createGlCustomShaderProgram, destroyGlCustomShaderProgram } from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomShaderProgram extends Entity {
  declare readonly raw: GlCustomShaderProgramRaw;

  constructor(raw: GlCustomShaderProgramRaw) {
    super(raw);
  }

  static createGlCustomShaderProgram(
    state: GlRenderState | GlRenderStateRaw,
    vertexSource: string,
    fragmentSource: string,
  ): GlCustomShaderProgram | null {
    const raw = createGlCustomShaderProgram(state instanceof Entity ? state.raw : state, vertexSource, fragmentSource);
    return raw === null || raw === undefined ? raw : GlCustomShaderProgram.from(raw);
  }

  static override from(raw: GlCustomShaderProgramRaw): GlCustomShaderProgram {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomShaderProgram(raw);
    if (wrapper instanceof GlCustomShaderProgram) return wrapper;
    throw new TypeError('Cannot create GlCustomShaderProgram: the entity already has a different wrapper');
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get native(): WebGLProgram {
    return this.raw.native;
  }

  destroy(): void {
    destroyGlCustomShaderProgram(this.raw);
  }
}
