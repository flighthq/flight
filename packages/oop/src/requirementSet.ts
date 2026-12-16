import type {
  Requirement,
  RequirementFacet,
  RequirementSet as RequirementSetRaw,
} from '@flighthq/requirement/contract';
import { createRequirementSet, diffRequirementSets, mergeRequirementSets } from '@flighthq/requirement/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RequirementSet extends Entity {
  declare readonly raw: RequirementSetRaw;

  constructor(raw: RequirementSetRaw) {
    super(raw);
  }

  static create(covers: Readonly<RequirementFacet[]>, requirements: Readonly<Requirement[]>): RequirementSet {
    return new RequirementSet(createRequirementSet(covers, requirements));
  }

  static override from(raw: RequirementSetRaw): RequirementSet {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RequirementSet(raw);
    if (wrapper instanceof RequirementSet) return wrapper;
    throw new TypeError('Cannot create RequirementSet: the entity already has a different wrapper');
  }

  /**
   * Unions known facts while retaining completeness only for facets every input inspected.
   */
  static merge(requirementSets: Readonly<Readonly<RequirementSetRaw>[]>): RequirementSet {
    return RequirementSet.from(mergeRequirementSets(requirementSets));
  }

  get covers(): RequirementFacet[] {
    return this.raw.covers;
  }

  get requirements(): Requirement[] {
    return this.raw.requirements;
  }

  /**
   * Subtracts facts only for facets that both operands inspected.
   */
  diff(baseline: RequirementSet | Readonly<RequirementSetRaw>): RequirementSet {
    return RequirementSet.from(diffRequirementSets(this.raw, baseline instanceof Entity ? baseline.raw : baseline));
  }
}
