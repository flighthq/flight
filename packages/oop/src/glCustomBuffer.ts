import type {
  GlContext,
  GlCustomBuffer as GlCustomBufferRaw,
  GlRenderState as GlRenderStateRaw,
} from '@flighthq/render-gl/contract';
import { createGlCustomBuffer, destroyGlCustomBuffer, writeGlCustomBuffer } from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlCustomBuffer extends Entity {
  declare readonly raw: GlCustomBufferRaw;

  constructor(raw: GlCustomBufferRaw) {
    super(raw);
  }

  static createGlCustomBuffer(
    state: GlRenderState | GlRenderStateRaw,
    size: number,
    usage: number,
  ): GlCustomBuffer | null {
    const raw = createGlCustomBuffer(state instanceof Entity ? state.raw : state, size, usage);
    return raw === null || raw === undefined ? raw : GlCustomBuffer.from(raw);
  }

  static override from(raw: GlCustomBufferRaw): GlCustomBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomBuffer(raw);
    if (wrapper instanceof GlCustomBuffer) return wrapper;
    throw new TypeError('Cannot create GlCustomBuffer: the entity already has a different wrapper');
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get native(): WebGLBuffer {
    return this.raw.native;
  }

  get shadow(): Uint8Array | null {
    return this.raw.shadow;
  }

  get size(): number {
    return this.raw.size;
  }

  get usage(): number {
    return this.raw.usage;
  }

  destroy(): void {
    destroyGlCustomBuffer(this.raw);
  }

  write(state: GlRenderState | GlRenderStateRaw, offset: number, bytes: Readonly<Uint8Array>): boolean {
    return writeGlCustomBuffer(state instanceof Entity ? state.raw : state, this.raw, offset, bytes);
  }
}
