import type { Physics2DSolverConfig as Physics2DSolverConfigRaw } from '@flighthq/physics2d/contract';
import { createPhysics2DSolverConfig, isPhysics2DSolverConfigValid } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DSolverConfig extends Entity {
  declare readonly raw: Physics2DSolverConfigRaw;

  constructor(raw: Physics2DSolverConfigRaw = createPhysics2DSolverConfig()) {
    super(raw);
  }

  static create(): Physics2DSolverConfig {
    return new Physics2DSolverConfig(createPhysics2DSolverConfig());
  }

  static override from(raw: Physics2DSolverConfigRaw): Physics2DSolverConfig {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DSolverConfig(raw);
    if (wrapper instanceof Physics2DSolverConfig) return wrapper;
    throw new TypeError('Cannot create Physics2DSolverConfig: the entity already has a different wrapper');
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

  get penetrationSlop(): number {
    return this.raw.penetrationSlop;
  }

  set penetrationSlop(value: number) {
    this.raw.penetrationSlop = value;
  }

  get positionCorrection(): number {
    return this.raw.positionCorrection;
  }

  set positionCorrection(value: number) {
    this.raw.positionCorrection = value;
  }

  get positionIterations(): number {
    return this.raw.positionIterations;
  }

  set positionIterations(value: number) {
    this.raw.positionIterations = value;
  }

  get restitutionThreshold(): number {
    return this.raw.restitutionThreshold;
  }

  set restitutionThreshold(value: number) {
    this.raw.restitutionThreshold = value;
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

  get timeToSleep(): number {
    return this.raw.timeToSleep;
  }

  set timeToSleep(value: number) {
    this.raw.timeToSleep = value;
  }

  get velocityIterations(): number {
    return this.raw.velocityIterations;
  }

  set velocityIterations(value: number) {
    this.raw.velocityIterations = value;
  }

  get warmStarting(): boolean {
    return this.raw.warmStarting;
  }

  set warmStarting(value: boolean) {
    this.raw.warmStarting = value;
  }

  isValid(): boolean {
    return isPhysics2DSolverConfigValid(this.raw);
  }
}
