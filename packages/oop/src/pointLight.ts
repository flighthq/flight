import type { Vector3 as Vector3Raw } from '@flighthq/geometry/contract';
import type { LightUnit, PointLight as PointLightRaw, PointLightOptions } from '@flighthq/lighting/contract';
import { PointLightKind, clonePointLight, createPointLight } from '@flighthq/lighting/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';
import { Vector3 } from './vector3.ts';

export class PointLight extends Light {
  static {
    registerEntityClass(PointLightKind, PointLight);
  }

  declare readonly raw: PointLightRaw;

  constructor(raw: PointLightRaw = createPointLight()) {
    super(raw);
  }

  static create(options?: Readonly<PointLightOptions>): PointLight {
    return new PointLight(createPointLight(options));
  }

  static override from(raw: PointLightRaw): PointLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PointLight
        ? (new Class(raw) as PointLight)
        : new PointLight(raw);
    }
    if (wrapper instanceof PointLight) return wrapper;
    throw new TypeError('Cannot create PointLight: the entity already has a different wrapper');
  }

  get castsShadow(): boolean {
    return this.raw.castsShadow;
  }

  set castsShadow(value: boolean) {
    this.raw.castsShadow = value;
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  get decay(): number {
    return this.raw.decay;
  }

  set decay(value: number) {
    this.raw.decay = value;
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

  override get kind(): 'PointLight' {
    return this.raw.kind;
  }

  override set kind(value: 'PointLight') {
    this.raw.kind = value;
  }

  get layerMask(): number {
    return this.raw.layerMask;
  }

  set layerMask(value: number) {
    this.raw.layerMask = value;
  }

  get normalBias(): number {
    return this.raw.normalBias;
  }

  set normalBias(value: number) {
    this.raw.normalBias = value;
  }

  get pcfRadius(): number {
    return this.raw.pcfRadius;
  }

  set pcfRadius(value: number) {
    this.raw.pcfRadius = value;
  }

  get position(): Vector3 {
    const raw = this.raw.position;
    return Vector3.from(raw);
  }

  set position(value: Vector3 | Vector3Raw) {
    this.raw.position = value instanceof Entity ? value.raw : value;
  }

  get priority(): number {
    return this.raw.priority;
  }

  set priority(value: number) {
    this.raw.priority = value;
  }

  get range(): number {
    return this.raw.range;
  }

  set range(value: number) {
    this.raw.range = value;
  }

  get shadowBias(): number {
    return this.raw.shadowBias;
  }

  set shadowBias(value: number) {
    this.raw.shadowBias = value;
  }

  get shadowFar(): number {
    return this.raw.shadowFar;
  }

  set shadowFar(value: number) {
    this.raw.shadowFar = value;
  }

  get shadowMapSize(): number {
    return this.raw.shadowMapSize;
  }

  set shadowMapSize(value: number) {
    this.raw.shadowMapSize = value;
  }

  get shadowNear(): number {
    return this.raw.shadowNear;
  }

  set shadowNear(value: number) {
    this.raw.shadowNear = value;
  }

  get shadowStrength(): number {
    return this.raw.shadowStrength;
  }

  set shadowStrength(value: number) {
    this.raw.shadowStrength = value;
  }

  clone(): PointLight {
    return PointLight.from(clonePointLight(this.raw));
  }
}
