import type {
  WgpuDevice as WgpuDeviceRaw,
  WgpuDeviceLostInfo,
  WgpuQueue,
  WgpuSupportedFeatures,
  WgpuSupportedLimits,
} from '@flighthq/render-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WgpuDevice extends Entity {
  declare readonly raw: WgpuDeviceRaw;

  constructor(raw: WgpuDeviceRaw) {
    super(raw);
  }

  static override from(raw: WgpuDeviceRaw): WgpuDevice {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuDevice(raw);
    if (wrapper instanceof WgpuDevice) return wrapper;
    throw new TypeError('Cannot create WgpuDevice: the entity already has a different wrapper');
  }

  get createBindGroup(): WgpuDeviceRaw['createBindGroup'] {
    return this.raw.createBindGroup;
  }

  get createBindGroupLayout(): WgpuDeviceRaw['createBindGroupLayout'] {
    return this.raw.createBindGroupLayout;
  }

  get createBuffer(): WgpuDeviceRaw['createBuffer'] {
    return this.raw.createBuffer;
  }

  get createCommandEncoder(): WgpuDeviceRaw['createCommandEncoder'] {
    return this.raw.createCommandEncoder;
  }

  get createPipelineLayout(): WgpuDeviceRaw['createPipelineLayout'] {
    return this.raw.createPipelineLayout;
  }

  get createRenderPipeline(): WgpuDeviceRaw['createRenderPipeline'] {
    return this.raw.createRenderPipeline;
  }

  get createSampler(): WgpuDeviceRaw['createSampler'] {
    return this.raw.createSampler;
  }

  get createShaderModule(): WgpuDeviceRaw['createShaderModule'] {
    return this.raw.createShaderModule;
  }

  get createTexture(): WgpuDeviceRaw['createTexture'] {
    return this.raw.createTexture;
  }

  get destroy(): WgpuDeviceRaw['destroy'] {
    return this.raw.destroy;
  }

  get features(): WgpuSupportedFeatures {
    return this.raw.features;
  }

  get limits(): WgpuSupportedLimits {
    return this.raw.limits;
  }

  get lost(): Promise<WgpuDeviceLostInfo> {
    return this.raw.lost;
  }

  get queue(): WgpuQueue {
    return this.raw.queue;
  }
}
