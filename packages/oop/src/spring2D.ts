import type {
  Spring as SpringRaw,
  Spring2D as Spring2DRaw,
  SpringConfig as SpringConfigRaw,
} from '@flighthq/spring/contract';
import {
  addSpringImpulse2D,
  createSpring2D,
  isSpring2DSettled,
  resetSpring2D,
  updateSpring2D,
} from '@flighthq/spring/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Spring } from './spring.ts';
import type { SpringConfig } from './springConfig.ts';

export class Spring2D extends Entity {
  declare readonly raw: Spring2DRaw;

  constructor(raw: Spring2DRaw = createSpring2D()) {
    super(raw);
  }

  static create(valueX?: number, valueY?: number, velocityX?: number, velocityY?: number): Spring2D {
    return new Spring2D(createSpring2D(valueX, valueY, velocityX, velocityY));
  }

  static override from(raw: Spring2DRaw): Spring2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Spring2D(raw);
    if (wrapper instanceof Spring2D) return wrapper;
    throw new TypeError('Cannot create Spring2D: the entity already has a different wrapper');
  }

  get x(): Spring {
    const raw = this.raw.x;
    return Spring.from(raw);
  }

  set x(value: Spring | SpringRaw) {
    this.raw.x = value instanceof Entity ? value.raw : value;
  }

  get y(): Spring {
    const raw = this.raw.y;
    return Spring.from(raw);
  }

  set y(value: Spring | SpringRaw) {
    this.raw.y = value instanceof Entity ? value.raw : value;
  }

  addImpulse2D(velocityX: number, velocityY: number): void {
    addSpringImpulse2D(this.raw, velocityX, velocityY);
  }

  isSettled(targetX: number, targetY: number, positionEpsilon?: number, velocityEpsilon?: number): boolean {
    return isSpring2DSettled(this.raw, targetX, targetY, positionEpsilon, velocityEpsilon);
  }

  reset(valueX: number, valueY: number, velocityX?: number, velocityY?: number): void {
    resetSpring2D(this.raw, valueX, valueY, velocityX, velocityY);
  }

  update(targetX: number, targetY: number, config: SpringConfig | Readonly<SpringConfigRaw>, deltaTime: number): void {
    updateSpring2D(this.raw, targetX, targetY, config instanceof Entity ? config.raw : config, deltaTime);
  }
}
