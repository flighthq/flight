import type { Spring as SpringRaw, SpringConfig as SpringConfigRaw } from '@flighthq/spring/contract';
import {
  addSpringImpulse,
  createSpring,
  isSpringSettled,
  resetSpring,
  updateSpring,
  updateSpringAngle,
} from '@flighthq/spring/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { SpringConfig } from './springConfig.ts';

export class Spring extends Entity {
  declare readonly raw: SpringRaw;

  constructor(raw: SpringRaw = createSpring()) {
    super(raw);
  }

  static create(value?: number, velocity?: number): Spring {
    return new Spring(createSpring(value, velocity));
  }

  static override from(raw: SpringRaw): Spring {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Spring(raw);
    if (wrapper instanceof Spring) return wrapper;
    throw new TypeError('Cannot create Spring: the entity already has a different wrapper');
  }

  get value(): number {
    return this.raw.value;
  }

  set value(value: number) {
    this.raw.value = value;
  }

  get velocity(): number {
    return this.raw.velocity;
  }

  set velocity(value: number) {
    this.raw.velocity = value;
  }

  addImpulse(velocity: number): void {
    addSpringImpulse(this.raw, velocity);
  }

  isSettled(target: number, positionEpsilon?: number, velocityEpsilon?: number): boolean {
    return isSpringSettled(this.raw, target, positionEpsilon, velocityEpsilon);
  }

  reset(value: number, velocity?: number): void {
    resetSpring(this.raw, value, velocity);
  }

  update(target: number, config: SpringConfig | Readonly<SpringConfigRaw>, deltaTime: number): void {
    updateSpring(this.raw, target, config instanceof Entity ? config.raw : config, deltaTime);
  }

  updateAngle(
    target: number,
    fullTurn: number,
    config: SpringConfig | Readonly<SpringConfigRaw>,
    deltaTime: number,
  ): void {
    updateSpringAngle(this.raw, target, fullTurn, config instanceof Entity ? config.raw : config, deltaTime);
  }
}
