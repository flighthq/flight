import type {
  WgpuBlendComponentRealization as WgpuBlendComponentRealizationRaw,
  WgpuBlendFactor,
  WgpuBlendOperation,
} from '@flighthq/render-wgpu/contract';
import { createWgpuBlendComponentRealization } from '@flighthq/render-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WgpuBlendComponentRealization extends Entity {
  declare readonly raw: WgpuBlendComponentRealizationRaw;

  constructor(raw: WgpuBlendComponentRealizationRaw) {
    super(raw);
  }

  static create(
    srcFactor: WgpuBlendFactor,
    dstFactor: WgpuBlendFactor,
    operation: WgpuBlendOperation,
  ): WgpuBlendComponentRealization {
    return new WgpuBlendComponentRealization(createWgpuBlendComponentRealization(srcFactor, dstFactor, operation));
  }

  static override from(raw: WgpuBlendComponentRealizationRaw): WgpuBlendComponentRealization {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuBlendComponentRealization(raw);
    if (wrapper instanceof WgpuBlendComponentRealization) return wrapper;
    throw new TypeError('Cannot create WgpuBlendComponentRealization: the entity already has a different wrapper');
  }

  get dstFactor(): WgpuBlendFactor {
    return this.raw.dstFactor;
  }

  get operation(): WgpuBlendOperation {
    return this.raw.operation;
  }

  get srcFactor(): WgpuBlendFactor {
    return this.raw.srcFactor;
  }
}
