import type { AmbientLight as AmbientLightRaw, AmbientLightOptions, LightUnit } from '@flighthq/lighting/contract';
import { AmbientLightKind, cloneAmbientLight, createAmbientLight } from '@flighthq/lighting/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';

export class AmbientLight extends Light {
  static {
    registerEntityClass(AmbientLightKind, AmbientLight);
  }

  declare readonly raw: AmbientLightRaw;

  constructor(raw: AmbientLightRaw = createAmbientLight()) {
    super(raw);
  }

  static create(options?: Readonly<AmbientLightOptions>): AmbientLight {
    return new AmbientLight(createAmbientLight(options));
  }

  static override from(raw: AmbientLightRaw): AmbientLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AmbientLight
        ? (new Class(raw) as AmbientLight)
        : new AmbientLight(raw);
    }
    if (wrapper instanceof AmbientLight) return wrapper;
    throw new TypeError('Cannot create AmbientLight: the entity already has a different wrapper');
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get intensity(): number {
    return this.raw.intensity;
  }

  set intensity(value: number) {
    this.raw.intensity = value;
  }

  get intensityUnit(): LightUnit {
    return this.raw.intensityUnit;
  }

  set intensityUnit(value: LightUnit) {
    this.raw.intensityUnit = value;
  }

  override get kind(): 'AmbientLight' {
    return this.raw.kind;
  }

  override set kind(value: 'AmbientLight') {
    this.raw.kind = value;
  }

  clone(): AmbientLight {
    return AmbientLight.from(cloneAmbientLight(this.raw));
  }
}
