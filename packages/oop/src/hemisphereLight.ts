import type {
  HemisphereLight as HemisphereLightRaw,
  HemisphereLightOptions,
  LightUnit,
} from '@flighthq/lighting/contract';
import { HemisphereLightKind, cloneHemisphereLight, createHemisphereLight } from '@flighthq/lighting/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';

export class HemisphereLight extends Light {
  static {
    registerEntityClass(HemisphereLightKind, HemisphereLight);
  }

  declare readonly raw: HemisphereLightRaw;

  constructor(raw: HemisphereLightRaw = createHemisphereLight()) {
    super(raw);
  }

  static create(options?: Readonly<HemisphereLightOptions>): HemisphereLight {
    return new HemisphereLight(createHemisphereLight(options));
  }

  static override from(raw: HemisphereLightRaw): HemisphereLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof HemisphereLight
        ? (new Class(raw) as HemisphereLight)
        : new HemisphereLight(raw);
    }
    if (wrapper instanceof HemisphereLight) return wrapper;
    throw new TypeError('Cannot create HemisphereLight: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get groundColor(): number {
    return this.raw.groundColor;
  }

  set groundColor(value: number) {
    this.raw.groundColor = value;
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

  override get kind(): 'HemisphereLight' {
    return this.raw.kind;
  }

  override set kind(value: 'HemisphereLight') {
    this.raw.kind = value;
  }

  get skyColor(): number {
    return this.raw.skyColor;
  }

  set skyColor(value: number) {
    this.raw.skyColor = value;
  }

  clone(): HemisphereLight {
    return HemisphereLight.from(cloneHemisphereLight(this.raw));
  }
}
