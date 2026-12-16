import type { Vector3 as Vector3Raw, Vector3Like } from '@flighthq/geometry/contract';
import type { AreaLight as AreaLightRaw, AreaLightOptions, LightUnit } from '@flighthq/lighting/contract';
import { AreaLightKind, cloneAreaLight, createAreaLight, setAreaLightOrientation } from '@flighthq/lighting/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';
import { Vector3 } from './vector3.ts';

export class AreaLight extends Light {
  static {
    registerEntityClass(AreaLightKind, AreaLight);
  }

  declare readonly raw: AreaLightRaw;

  constructor(raw: AreaLightRaw = createAreaLight()) {
    super(raw);
  }

  static create(options?: Readonly<AreaLightOptions>): AreaLight {
    return new AreaLight(createAreaLight(options));
  }

  static override from(raw: AreaLightRaw): AreaLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AreaLight
        ? (new Class(raw) as AreaLight)
        : new AreaLight(raw);
    }
    if (wrapper instanceof AreaLight) return wrapper;
    throw new TypeError('Cannot create AreaLight: the entity already has a different wrapper');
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

  override get kind(): 'AreaLight' {
    return this.raw.kind;
  }

  override set kind(value: 'AreaLight') {
    this.raw.kind = value;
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

  get range(): number {
    return this.raw.range;
  }

  set range(value: number) {
    this.raw.range = value;
  }

  get right(): Vector3 {
    const raw = this.raw.right;
    return Vector3.from(raw);
  }

  set right(value: Vector3 | Vector3Raw) {
    this.raw.right = value instanceof Entity ? value.raw : value;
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

  get up(): Vector3 {
    const raw = this.raw.up;
    return Vector3.from(raw);
  }

  set up(value: Vector3 | Vector3Raw) {
    this.raw.up = value instanceof Entity ? value.raw : value;
  }

  clone(): AreaLight {
    return AreaLight.from(cloneAreaLight(this.raw));
  }

  setOrientation(
    direction: Vector3 | Readonly<Vector3Like>,
    right: Vector3 | Readonly<Vector3Like>,
    up: Vector3 | Readonly<Vector3Like>,
  ): this {
    setAreaLightOrientation(
      this.raw,
      direction instanceof Entity ? direction.raw : direction,
      right instanceof Entity ? right.raw : right,
      up instanceof Entity ? up.raw : up,
    );
    return this;
  }
}
