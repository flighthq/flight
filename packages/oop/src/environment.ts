import type { Environment as EnvironmentRaw, EnvironmentOptions } from '@flighthq/lighting/contract';
import { EnvironmentKind, cloneEnvironment, createEnvironment } from '@flighthq/lighting/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';

export class Environment extends Light {
  static {
    registerEntityClass(EnvironmentKind, Environment);
  }

  declare readonly raw: EnvironmentRaw;

  constructor(raw: EnvironmentRaw = createEnvironment()) {
    super(raw);
  }

  static create(options?: Readonly<EnvironmentOptions>): Environment {
    return new Environment(createEnvironment(options));
  }

  static override from(raw: EnvironmentRaw): Environment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Environment
        ? (new Class(raw) as Environment)
        : new Environment(raw);
    }
    if (wrapper instanceof Environment) return wrapper;
    throw new TypeError('Cannot create Environment: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get environment(): Texture | null {
    return this.raw.environment;
  }

  set environment(value: Texture | null) {
    this.raw.environment = value;
  }

  get intensity(): number {
    return this.raw.intensity;
  }

  set intensity(value: number) {
    this.raw.intensity = value;
  }

  override get kind(): 'Environment' {
    return this.raw.kind;
  }

  override set kind(value: 'Environment') {
    this.raw.kind = value;
  }

  clone(): Environment {
    return Environment.from(cloneEnvironment(this.raw));
  }
}
