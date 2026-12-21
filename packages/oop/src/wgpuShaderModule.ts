import type {
  WgpuCustomRenderPipelineDescriptor,
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuShaderModule as WgpuShaderModuleRaw,
} from '@flighthq/render-wgpu/contract';
import { createWgpuRenderPipelineDescriptor, createWgpuShaderModule } from '@flighthq/render-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { WgpuRenderState } from './wgpuRenderState.ts';

export class WgpuShaderModule extends Entity {
  declare readonly raw: WgpuShaderModuleRaw;

  constructor(raw: WgpuShaderModuleRaw) {
    super(raw);
  }

  static create(state: WgpuRenderState | WgpuRenderStateRaw, wgsl: string): WgpuShaderModule {
    return new WgpuShaderModule(createWgpuShaderModule(state instanceof Entity ? state.raw : state, wgsl));
  }

  static override from(raw: WgpuShaderModuleRaw): WgpuShaderModule {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuShaderModule(raw);
    if (wrapper instanceof WgpuShaderModule) return wrapper;
    throw new TypeError('Cannot create WgpuShaderModule: the entity already has a different wrapper');
  }

  get getCompilationInfo(): WgpuShaderModuleRaw['getCompilationInfo'] {
    return this.raw.getCompilationInfo;
  }

  get label(): string {
    return this.raw.label;
  }

  set label(value: string) {
    this.raw.label = value;
  }

  createRenderPipelineDescriptor(vertexEntry: string, fragmentEntry: string): WgpuCustomRenderPipelineDescriptor {
    return createWgpuRenderPipelineDescriptor(this.raw, vertexEntry, fragmentEntry);
  }
}
