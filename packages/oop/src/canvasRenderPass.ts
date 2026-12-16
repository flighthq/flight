import type { Matrix as MatrixRaw } from '@flighthq/geometry/contract';
import type { RenderTargetClear } from '@flighthq/render/contract';
import type {
  CanvasRenderPass as CanvasRenderPassRaw,
  CanvasRenderPassViewport,
  CanvasRenderState as CanvasRenderStateRaw,
  CanvasRenderTarget,
  CanvasSavedPassState,
} from '@flighthq/scene2d-canvas/contract';
import { beginCanvasRenderPass, endCanvasRenderPass, renderCanvasScene2D } from '@flighthq/scene2d-canvas/contract';
import type { Node2D as Node2DRaw } from '@flighthq/scene2d/contract';

import { CanvasRenderState } from './canvasRenderState.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Node2D } from './node2D.ts';

export class CanvasRenderPass extends Entity {
  declare readonly raw: CanvasRenderPassRaw;

  constructor(raw: CanvasRenderPassRaw) {
    super(raw);
  }

  static begin(
    state: CanvasRenderState | CanvasRenderStateRaw,
    target: CanvasRenderTarget,
    clear?: Readonly<RenderTargetClear>,
  ): CanvasRenderPass {
    return CanvasRenderPass.from(beginCanvasRenderPass(state instanceof Entity ? state.raw : state, target, clear));
  }

  static override from(raw: CanvasRenderPassRaw): CanvasRenderPass {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasRenderPass(raw);
    if (wrapper instanceof CanvasRenderPass) return wrapper;
    throw new TypeError('Cannot create CanvasRenderPass: the entity already has a different wrapper');
  }

  get context(): CanvasRenderingContext2D {
    return this.raw.context;
  }

  set context(value: CanvasRenderingContext2D) {
    this.raw.context = value;
  }

  get saved(): CanvasSavedPassState {
    return this.raw.saved;
  }

  set saved(value: CanvasSavedPassState) {
    this.raw.saved = value;
  }

  get state(): CanvasRenderState {
    const raw = this.raw.state;
    return CanvasRenderState.from(raw);
  }

  set state(value: CanvasRenderState | CanvasRenderStateRaw) {
    this.raw.state = value instanceof Entity ? value.raw : value;
  }

  get target(): CanvasRenderTarget {
    return this.raw.target;
  }

  set target(value: CanvasRenderTarget) {
    this.raw.target = value;
  }

  get viewport(): CanvasRenderPassViewport {
    return this.raw.viewport;
  }

  set viewport(value: CanvasRenderPassViewport) {
    this.raw.viewport = value;
  }

  end(): void {
    endCanvasRenderPass(this.raw);
  }

  renderScene2D(source: Node2D | Node2DRaw, renderTransform?: Matrix | Readonly<MatrixRaw> | null): void {
    renderCanvasScene2D(
      this.raw,
      source instanceof Entity ? source.raw : source,
      renderTransform instanceof Entity ? renderTransform.raw : renderTransform,
    );
  }
}
