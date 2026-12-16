import type {
  WgpuRenderPass as WgpuRenderPassRaw,
  WgpuRenderPassEncoder,
  WgpuRenderPassViewport,
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuRenderTarget,
  WgpuSavedPassState,
  WgpuTextureView,
} from '@flighthq/render-wgpu/contract';
import { beginWgpuRenderPass, endWgpuRenderPass } from '@flighthq/render-wgpu/contract';
import type { RenderTargetClear } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { WgpuRenderState } from './wgpuRenderState.ts';

export class WgpuRenderPass extends Entity {
  declare readonly raw: WgpuRenderPassRaw;

  constructor(raw: WgpuRenderPassRaw) {
    super(raw);
  }

  static begin(
    state: WgpuRenderState | WgpuRenderStateRaw,
    target: WgpuRenderTarget,
    clear?: Readonly<RenderTargetClear>,
  ): WgpuRenderPass {
    return WgpuRenderPass.from(beginWgpuRenderPass(state instanceof Entity ? state.raw : state, target, clear));
  }

  static override from(raw: WgpuRenderPassRaw): WgpuRenderPass {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuRenderPass(raw);
    if (wrapper instanceof WgpuRenderPass) return wrapper;
    throw new TypeError('Cannot create WgpuRenderPass: the entity already has a different wrapper');
  }

  get colorView(): WgpuTextureView {
    return this.raw.colorView;
  }

  set colorView(value: WgpuTextureView) {
    this.raw.colorView = value;
  }

  get encoder(): WgpuRenderPassEncoder | null {
    return this.raw.encoder;
  }

  set encoder(value: WgpuRenderPassEncoder | null) {
    this.raw.encoder = value;
  }

  get ownsFrame(): boolean {
    return this.raw.ownsFrame;
  }

  set ownsFrame(value: boolean) {
    this.raw.ownsFrame = value;
  }

  get physicalScissor(): [number, number, number, number] {
    return this.raw.physicalScissor;
  }

  set physicalScissor(value: [number, number, number, number]) {
    this.raw.physicalScissor = value;
  }

  get saved(): WgpuSavedPassState {
    return this.raw.saved;
  }

  set saved(value: WgpuSavedPassState) {
    this.raw.saved = value;
  }

  get state(): WgpuRenderState {
    const raw = this.raw.state;
    return WgpuRenderState.from(raw);
  }

  set state(value: WgpuRenderState | WgpuRenderStateRaw) {
    this.raw.state = value instanceof Entity ? value.raw : value;
  }

  get target(): WgpuRenderTarget {
    return this.raw.target;
  }

  set target(value: WgpuRenderTarget) {
    this.raw.target = value;
  }

  get viewport(): WgpuRenderPassViewport {
    return this.raw.viewport;
  }

  set viewport(value: WgpuRenderPassViewport) {
    this.raw.viewport = value;
  }

  end(): void {
    endWgpuRenderPass(this.raw);
  }
}
