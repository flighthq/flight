import type { Physics3DSequentialImpulseConfig as Physics3DSequentialImpulseConfigRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DSequentialImpulseConfig } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DSequentialImpulseConfig extends Entity {
  declare readonly raw: Physics3DSequentialImpulseConfigRaw;

  constructor(raw: Physics3DSequentialImpulseConfigRaw = createPhysics3DSequentialImpulseConfig()) {
    super(raw);
  }

  static create(): Physics3DSequentialImpulseConfig {
    return new Physics3DSequentialImpulseConfig(createPhysics3DSequentialImpulseConfig());
  }

  static override from(raw: Physics3DSequentialImpulseConfigRaw): Physics3DSequentialImpulseConfig {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DSequentialImpulseConfig(raw);
    if (wrapper instanceof Physics3DSequentialImpulseConfig) return wrapper;
    throw new TypeError('Cannot create Physics3DSequentialImpulseConfig: the entity already has a different wrapper');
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
}
