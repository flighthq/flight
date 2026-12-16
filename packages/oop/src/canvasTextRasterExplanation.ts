import type {
  CanvasTextRasterExplanation as CanvasTextRasterExplanationRaw,
  CanvasTextRasterExplanationReason,
} from '@flighthq/surface/contract';
import { createCanvasTextRasterExplanation } from '@flighthq/surface/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasTextRasterExplanation extends Entity {
  declare readonly raw: CanvasTextRasterExplanationRaw;

  constructor(raw: CanvasTextRasterExplanationRaw = createCanvasTextRasterExplanation()) {
    super(raw);
  }

  static create(): CanvasTextRasterExplanation {
    return new CanvasTextRasterExplanation(createCanvasTextRasterExplanation());
  }

  static override from(raw: CanvasTextRasterExplanationRaw): CanvasTextRasterExplanation {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasTextRasterExplanation(raw);
    if (wrapper instanceof CanvasTextRasterExplanation) return wrapper;
    throw new TypeError('Cannot create CanvasTextRasterExplanation: the entity already has a different wrapper');
  }

  get reason(): CanvasTextRasterExplanationReason {
    return this.raw.reason;
  }

  set reason(value: CanvasTextRasterExplanationReason) {
    this.raw.reason = value;
  }

  get unsupported(): string[] {
    return this.raw.unsupported;
  }

  set unsupported(value: string[]) {
    this.raw.unsupported = value;
  }
}
