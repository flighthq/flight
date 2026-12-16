import type {
  TextureContainerKind,
  TextureContainerParseExplanation as TextureContainerParseExplanationRaw,
  TextureContainerParseFailureReason,
} from '@flighthq/texture-formats/contract';
import {
  getTextureContainerKindFromParseExplanation,
  getTextureContainerParseExplanationReason,
} from '@flighthq/texture-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextureContainerParseExplanation extends Entity {
  declare readonly raw: TextureContainerParseExplanationRaw;

  constructor(raw: TextureContainerParseExplanationRaw) {
    super(raw);
  }

  static override from(raw: TextureContainerParseExplanationRaw): TextureContainerParseExplanation {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextureContainerParseExplanation(raw);
    if (wrapper instanceof TextureContainerParseExplanation) return wrapper;
    throw new TypeError('Cannot create TextureContainerParseExplanation: the entity already has a different wrapper');
  }

  get container(): TextureContainerKind | null {
    return this.raw.container;
  }

  /** Return the container kind recorded in the parse explanation, if one was detected. */
  get kindFromParseExplanation(): TextureContainerKind | null {
    return getTextureContainerKindFromParseExplanation(this.raw);
  }

  get reason(): TextureContainerParseFailureReason {
    return this.raw.reason;
  }

  /** Return the failure reason recorded in the parse explanation. */
  getReason(): TextureContainerParseExplanationRaw['reason'] {
    return getTextureContainerParseExplanationReason(this.raw);
  }
}
