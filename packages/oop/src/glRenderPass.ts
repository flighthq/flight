import type { Viewport as ViewportRaw } from '@flighthq/node/contract';
import type {
  GlContext,
  GlRenderPass as GlRenderPassRaw,
  GlRenderState as GlRenderStateRaw,
  GlRenderTarget as GlRenderTargetRaw,
} from '@flighthq/render-gl/contract';
import { beginGlRenderPass, endGlRenderPass } from '@flighthq/render-gl/contract';
import type { RenderTargetClear } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlRenderState } from './glRenderState.ts';
import { GlRenderTarget } from './glRenderTarget.ts';
import type { Viewport } from './viewport.ts';

export class GlRenderPass extends Entity {
  declare readonly raw: GlRenderPassRaw;

  constructor(raw: GlRenderPassRaw) {
    super(raw);
  }

  static begin(
    state: GlRenderState | GlRenderStateRaw,
    target: GlRenderTarget | GlRenderTargetRaw,
    clear?: Readonly<RenderTargetClear>,
    viewport?: Viewport | Readonly<ViewportRaw>,
  ): GlRenderPass {
    return GlRenderPass.from(
      beginGlRenderPass(
        state instanceof Entity ? state.raw : state,
        target instanceof Entity ? target.raw : target,
        clear,
        viewport instanceof Entity ? viewport.raw : viewport,
      ),
    );
  }

  static override from(raw: GlRenderPassRaw): GlRenderPass {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlRenderPass(raw);
    if (wrapper instanceof GlRenderPass) return wrapper;
    throw new TypeError('Cannot create GlRenderPass: the entity already has a different wrapper');
  }

  get gl(): GlContext {
    return this.raw.gl;
  }

  get state(): GlRenderState {
    const raw = this.raw.state;
    return GlRenderState.from(raw);
  }

  get target(): GlRenderTarget {
    const raw = this.raw.target;
    return GlRenderTarget.from(raw);
  }

  end(): void {
    endGlRenderPass(this.raw);
  }
}
