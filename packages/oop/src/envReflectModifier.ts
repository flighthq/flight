import type {
  EnvReflectModifier as EnvReflectModifierRaw,
  EnvReflectModifierOptions,
} from '@flighthq/shading/contract';
import { EnvReflectModifierKind, createEnvReflectModifier } from '@flighthq/shading/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class EnvReflectModifier extends Modifier {
  static {
    registerEntityClass(EnvReflectModifierKind, EnvReflectModifier);
  }

  declare readonly raw: EnvReflectModifierRaw;

  constructor(raw: EnvReflectModifierRaw = createEnvReflectModifier()) {
    super(raw);
  }

  static create(options?: Readonly<EnvReflectModifierOptions>): EnvReflectModifier {
    return new EnvReflectModifier(createEnvReflectModifier(options));
  }

  static override from(raw: EnvReflectModifierRaw): EnvReflectModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof EnvReflectModifier
        ? (new Class(raw) as EnvReflectModifier)
        : new EnvReflectModifier(raw);
    }
    if (wrapper instanceof EnvReflectModifier) return wrapper;
    throw new TypeError('Cannot create EnvReflectModifier: the entity already has a different wrapper');
  }

  get fresnelBias(): number | undefined {
    return this.raw.fresnelBias;
  }

  set fresnelBias(value: number | undefined) {
    this.raw.fresnelBias = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'EnvReflectModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'EnvReflectModifier') {
    this.raw.kind = value;
  }

  get roughness(): number | undefined {
    return this.raw.roughness;
  }

  set roughness(value: number | undefined) {
    this.raw.roughness = value;
  }

  override get slot(): 'Effect' {
    return this.raw.slot;
  }

  override set slot(value: 'Effect') {
    this.raw.slot = value;
  }

  get tint(): number {
    return this.raw.tint;
  }

  set tint(value: number) {
    this.raw.tint = value;
  }
}
