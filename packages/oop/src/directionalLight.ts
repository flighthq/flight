import type { Vector3 as Vector3Raw } from '@flighthq/geometry/contract';
import type {
  DirectionalLight as DirectionalLightRaw,
  DirectionalLightOptions,
  LightUnit,
} from '@flighthq/lighting/contract';
import {
  DirectionalLightKind,
  cloneDirectionalLight,
  createDirectionalLight,
  setDirectionalLightDirection,
  setDirectionalLightTarget,
} from '@flighthq/lighting/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Light } from './light.ts';
import { Vector3 } from './vector3.ts';

export class DirectionalLight extends Light {
  static {
    registerEntityClass(DirectionalLightKind, DirectionalLight);
  }

  declare readonly raw: DirectionalLightRaw;

  constructor(raw: DirectionalLightRaw = createDirectionalLight()) {
    super(raw);
  }

  static create(options?: Readonly<DirectionalLightOptions>): DirectionalLight {
    return new DirectionalLight(createDirectionalLight(options));
  }

  static override from(raw: DirectionalLightRaw): DirectionalLight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DirectionalLight
        ? (new Class(raw) as DirectionalLight)
        : new DirectionalLight(raw);
    }
    if (wrapper instanceof DirectionalLight) return wrapper;
    throw new TypeError('Cannot create DirectionalLight: the entity already has a different wrapper');
  }

  get cascadeCount(): number {
    return this.raw.cascadeCount;
  }

  set cascadeCount(value: number) {
    this.raw.cascadeCount = value;
  }

  get cascadeSplits(): number[] {
    return this.raw.cascadeSplits;
  }

  set cascadeSplits(value: number[]) {
    this.raw.cascadeSplits = value;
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

  override get kind(): 'DirectionalLight' {
    return this.raw.kind;
  }

  override set kind(value: 'DirectionalLight') {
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

  clone(): DirectionalLight {
    return DirectionalLight.from(cloneDirectionalLight(this.raw));
  }

  setDirection(x: number, y: number, z: number): this {
    setDirectionalLightDirection(this.raw, x, y, z);
    return this;
  }

  setTarget(fromX: number, fromY: number, fromZ: number, toX: number, toY: number, toZ: number): this {
    setDirectionalLightTarget(this.raw, fromX, fromY, fromZ, toX, toY, toZ);
    return this;
  }
}
