import type {
  Spring as SpringRaw,
  Spring3D as Spring3DRaw,
  SpringConfig as SpringConfigRaw,
} from '@flighthq/spring/contract';
import {
  addSpringImpulse3D,
  createSpring3D,
  isSpring3DSettled,
  resetSpring3D,
  updateSpring3D,
} from '@flighthq/spring/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Spring } from './spring.ts';
import type { SpringConfig } from './springConfig.ts';

export class Spring3D extends Entity {
  declare readonly raw: Spring3DRaw;

  constructor(raw: Spring3DRaw = createSpring3D()) {
    super(raw);
  }

  static create(
    valueX?: number,
    valueY?: number,
    valueZ?: number,
    velocityX?: number,
    velocityY?: number,
    velocityZ?: number,
  ): Spring3D {
    return new Spring3D(createSpring3D(valueX, valueY, valueZ, velocityX, velocityY, velocityZ));
  }

  static override from(raw: Spring3DRaw): Spring3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Spring3D(raw);
    if (wrapper instanceof Spring3D) return wrapper;
    throw new TypeError('Cannot create Spring3D: the entity already has a different wrapper');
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

  get z(): Spring {
    const raw = this.raw.z;
    return Spring.from(raw);
  }

  set z(value: Spring | SpringRaw) {
    this.raw.z = value instanceof Entity ? value.raw : value;
  }

  addImpulse3D(velocityX: number, velocityY: number, velocityZ: number): void {
    addSpringImpulse3D(this.raw, velocityX, velocityY, velocityZ);
  }

  isSettled(
    targetX: number,
    targetY: number,
    targetZ: number,
    positionEpsilon?: number,
    velocityEpsilon?: number,
  ): boolean {
    return isSpring3DSettled(this.raw, targetX, targetY, targetZ, positionEpsilon, velocityEpsilon);
  }

  reset(
    valueX: number,
    valueY: number,
    valueZ: number,
    velocityX?: number,
    velocityY?: number,
    velocityZ?: number,
  ): void {
    resetSpring3D(this.raw, valueX, valueY, valueZ, velocityX, velocityY, velocityZ);
  }

  update(
    targetX: number,
    targetY: number,
    targetZ: number,
    config: SpringConfig | Readonly<SpringConfigRaw>,
    deltaTime: number,
  ): void {
    updateSpring3D(this.raw, targetX, targetY, targetZ, config instanceof Entity ? config.raw : config, deltaTime);
  }
}
