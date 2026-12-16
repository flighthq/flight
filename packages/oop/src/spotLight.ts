import type { Vector3 as Vector3Raw } from '@flighthq/geometry/contract';
import type {
  LightUnit,
  SpotLight as SpotLightRaw,
  SpotLightConeAngles,
  SpotLightOptions,
} from '@flighthq/lighting/contract';
import {
  SpotLightKind,
  cloneSpotLight,
  createSpotLight,
  getSpotLightConeDegrees,
  setSpotLightBlend,
  setSpotLightCone,
  setSpotLightDirection,
  setSpotLightTarget,
} from '@flighthq/lighting/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';
import { Vector3 } from './vector3.ts';

export class SpotLight extends Light {
  static {
    registerEntityClass(SpotLightKind, SpotLight);
  }

  declare readonly raw: SpotLightRaw;

  constructor(raw: SpotLightRaw = createSpotLight()) {
    super(raw);
  }

  static create(options?: Readonly<SpotLightOptions>): SpotLight {
    return new SpotLight(createSpotLight(options));
  }

  static override from(raw: SpotLightRaw): SpotLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SpotLight
        ? (new Class(raw) as SpotLight)
        : new SpotLight(raw);
    }
    if (wrapper instanceof SpotLight) return wrapper;
    throw new TypeError('Cannot create SpotLight: the entity already has a different wrapper');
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

  get direction(): Vector3 {
    const raw = this.raw.direction;
    return Vector3.from(raw);
  }

  set direction(value: Vector3 | Vector3Raw) {
    this.raw.direction = value instanceof Entity ? value.raw : value;
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get innerConeCos(): number {
    return this.raw.innerConeCos;
  }

  set innerConeCos(value: number) {
    this.raw.innerConeCos = value;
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

  override get kind(): 'SpotLight' {
    return this.raw.kind;
  }

  override set kind(value: 'SpotLight') {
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

  get outerConeCos(): number {
    return this.raw.outerConeCos;
  }

  set outerConeCos(value: number) {
    this.raw.outerConeCos = value;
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

  get spotBlend(): number {
    return this.raw.spotBlend;
  }

  set spotBlend(value: number) {
    this.raw.spotBlend = value;
  }

  clone(): SpotLight {
    return SpotLight.from(cloneSpotLight(this.raw));
  }

  getConeDegrees(out: SpotLightConeAngles): void {
    getSpotLightConeDegrees(out, this.raw);
  }

  setBlend(blend: number): this {
    setSpotLightBlend(this.raw, blend);
    return this;
  }

  setCone(innerDegrees: number, outerDegrees: number): this {
    setSpotLightCone(this.raw, innerDegrees, outerDegrees);
    return this;
  }

  setDirection(x: number, y: number, z: number): this {
    setSpotLightDirection(this.raw, x, y, z);
    return this;
  }

  setTarget(targetX: number, targetY: number, targetZ: number): this {
    setSpotLightTarget(this.raw, targetX, targetY, targetZ);
    return this;
  }
}
