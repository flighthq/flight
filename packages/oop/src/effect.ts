import type { Effect as EffectRaw, EffectFieldRoles, EffectInput } from '@flighthq/effects/contract';
import {
  canLerpEffects,
  getEffectInputs,
  lerpEffect,
  normalizeEffect,
  setEffectStepName,
} from '@flighthq/effects/contract';
import type { Kind } from '@flighthq/entity/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Effect extends Entity {
  declare readonly raw: EffectRaw;

  constructor(raw: EffectRaw) {
    super(raw);
  }

  static override from(raw: EffectRaw): Effect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Effect ? (new Class(raw) as Effect) : new Effect(raw);
    }
    if (wrapper instanceof Effect) return wrapper;
    throw new TypeError('Cannot create Effect: the entity already has a different wrapper');
  }

  get inputs(): readonly EffectInput[] {
    return getEffectInputs(this.raw);
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  set kind(value: Kind) {
    this.raw.kind = value;
  }

  get stepName(): string | undefined {
    return this.raw.stepName;
  }

  /** Names a step for later custom shader inputs. An empty name removes the label. */
  set stepName(name: string) {
    setEffectStepName(this.raw, name);
  }

  canLerp(b: Effect | Readonly<EffectRaw>): boolean {
    return canLerpEffects(this.raw, b instanceof Entity ? b.raw : b);
  }

  lerp(b: Effect | Readonly<EffectRaw>, t: number, out: Effect | EffectRaw, roles?: EffectFieldRoles): boolean {
    return lerpEffect(this.raw, b instanceof Entity ? b.raw : b, t, out instanceof Entity ? out.raw : out, roles);
  }

  normalize(out: Effect | EffectRaw): boolean {
    return normalizeEffect(this.raw, out instanceof Entity ? out.raw : out);
  }
}
