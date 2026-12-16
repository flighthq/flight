import type {
  WgpuBlendFactor,
  WgpuBlendOperation,
  WgpuBlendRealization as WgpuBlendRealizationRaw,
} from '@flighthq/render-wgpu/contract';
import { createWgpuBlendRealization } from '@flighthq/render-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { WgpuBlendComponentRealization } from './wgpuBlendComponentRealization.ts';

export class WgpuBlendRealization extends Entity {
  declare readonly raw: WgpuBlendRealizationRaw;

  constructor(raw: WgpuBlendRealizationRaw) {
    super(raw);
  }

  static create(
    colorSrcFactor: WgpuBlendFactor,
    colorDstFactor: WgpuBlendFactor,
    colorOperation: WgpuBlendOperation,
    alphaSrcFactor: WgpuBlendFactor,
    alphaDstFactor: WgpuBlendFactor,
    alphaOperation: WgpuBlendOperation,
  ): WgpuBlendRealization {
    return new WgpuBlendRealization(
      createWgpuBlendRealization(
        colorSrcFactor,
        colorDstFactor,
        colorOperation,
        alphaSrcFactor,
        alphaDstFactor,
        alphaOperation,
      ),
    );
  }

  static override from(raw: WgpuBlendRealizationRaw): WgpuBlendRealization {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuBlendRealization(raw);
    if (wrapper instanceof WgpuBlendRealization) return wrapper;
    throw new TypeError('Cannot create WgpuBlendRealization: the entity already has a different wrapper');
  }

  get alpha(): WgpuBlendComponentRealization {
    const raw = this.raw.alpha;
    return WgpuBlendComponentRealization.from(raw);
  }

  get color(): WgpuBlendComponentRealization {
    const raw = this.raw.color;
    return WgpuBlendComponentRealization.from(raw);
  }
}
