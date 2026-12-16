import type {
  MorphShapeGradientEndpoint as MorphShapeGradientEndpointRaw,
  MorphShapeGradientEndpointExplanation,
} from '@flighthq/shape/contract';
import { explainMorphShapeGradientEndpoints, getMorphShapeGradientEndpointIssue } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Matrix } from './matrix.ts';

export class MorphShapeGradientEndpoint extends Entity {
  declare readonly raw: MorphShapeGradientEndpointRaw;

  constructor(raw: MorphShapeGradientEndpointRaw) {
    super(raw);
  }

  static override from(raw: MorphShapeGradientEndpointRaw): MorphShapeGradientEndpoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MorphShapeGradientEndpoint(raw);
    if (wrapper instanceof MorphShapeGradientEndpoint) return wrapper;
    throw new TypeError('Cannot create MorphShapeGradientEndpoint: the entity already has a different wrapper');
  }

  get alphas(): readonly number[] {
    return this.raw.alphas;
  }

  get colors(): readonly number[] {
    return this.raw.colors;
  }

  get focalPointRatio(): number | undefined {
    return this.raw.focalPointRatio;
  }

  get matrix(): Matrix | null | undefined {
    const raw = this.raw.matrix;
    return raw === null || raw === undefined ? raw : Matrix.from(raw);
  }

  get ratios(): readonly number[] {
    return this.raw.ratios;
  }

  explain(
    end: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>,
  ): MorphShapeGradientEndpointExplanation {
    return explainMorphShapeGradientEndpoints(this.raw, end instanceof Entity ? end.raw : end);
  }

  getIssue(end: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>): number {
    return getMorphShapeGradientEndpointIssue(this.raw, end instanceof Entity ? end.raw : end);
  }
}
