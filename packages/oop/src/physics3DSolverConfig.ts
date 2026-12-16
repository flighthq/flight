import type {
  Physics3DSequentialImpulseConfig as Physics3DSequentialImpulseConfigRaw,
  Physics3DSolverConfig as Physics3DSolverConfigRaw,
} from '@flighthq/physics3d/contract';
import {
  createPhysics3DSolverConfig,
  isPhysics3DPositionIterationsValid,
  isPhysics3DSolverConfigValid,
  isPhysics3DSubstepsValid,
  isPhysics3DVelocityIterationsValid,
} from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Physics3DSequentialImpulseConfig } from './physics3DSequentialImpulseConfig.ts';

export class Physics3DSolverConfig extends Entity {
  declare readonly raw: Physics3DSolverConfigRaw;

  constructor(raw: Physics3DSolverConfigRaw = createPhysics3DSolverConfig()) {
    super(raw);
  }

  static create(): Physics3DSolverConfig {
    return new Physics3DSolverConfig(createPhysics3DSolverConfig());
  }

  static override from(raw: Physics3DSolverConfigRaw): Physics3DSolverConfig {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DSolverConfig(raw);
    if (wrapper instanceof Physics3DSolverConfig) return wrapper;
    throw new TypeError('Cannot create Physics3DSolverConfig: the entity already has a different wrapper');
  }

  get allowSleeping(): boolean {
    return this.raw.allowSleeping;
  }

  set allowSleeping(value: boolean) {
    this.raw.allowSleeping = value;
  }

  get continuousCollision(): boolean {
    return this.raw.continuousCollision;
  }

  set continuousCollision(value: boolean) {
    this.raw.continuousCollision = value;
  }

  get maxCcdRotationSubsteps(): number {
    return this.raw.maxCcdRotationSubsteps;
  }

  set maxCcdRotationSubsteps(value: number) {
    this.raw.maxCcdRotationSubsteps = value;
  }

  get maxCcdSubsteps(): number {
    return this.raw.maxCcdSubsteps;
  }

  set maxCcdSubsteps(value: number) {
    this.raw.maxCcdSubsteps = value;
  }

  get sequentialImpulse(): Physics3DSequentialImpulseConfig {
    const raw = this.raw.sequentialImpulse;
    return Physics3DSequentialImpulseConfig.from(raw);
  }

  set sequentialImpulse(value: Physics3DSequentialImpulseConfig | Physics3DSequentialImpulseConfigRaw) {
    this.raw.sequentialImpulse = value instanceof Entity ? value.raw : value;
  }

  get sleepAngularThreshold(): number {
    return this.raw.sleepAngularThreshold;
  }

  set sleepAngularThreshold(value: number) {
    this.raw.sleepAngularThreshold = value;
  }

  get sleepLinearThreshold(): number {
    return this.raw.sleepLinearThreshold;
  }

  set sleepLinearThreshold(value: number) {
    this.raw.sleepLinearThreshold = value;
  }

  get substeps(): number {
    return this.raw.substeps;
  }

  set substeps(value: number) {
    this.raw.substeps = value;
  }

  get timeToSleep(): number {
    return this.raw.timeToSleep;
  }

  set timeToSleep(value: number) {
    this.raw.timeToSleep = value;
  }

  isPositionIterationsValid(): boolean {
    return isPhysics3DPositionIterationsValid(this.raw);
  }

  isSubstepsValid(): boolean {
    return isPhysics3DSubstepsValid(this.raw);
  }

  isValid(): boolean {
    return isPhysics3DSolverConfigValid(this.raw);
  }

  isVelocityIterationsValid(): boolean {
    return isPhysics3DVelocityIterationsValid(this.raw);
  }
}
