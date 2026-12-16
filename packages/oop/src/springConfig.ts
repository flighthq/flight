import type { SpringConfig as SpringConfigRaw } from '@flighthq/spring/contract';
import { createSpringConfig, createSpringConfigFromPhysical } from '@flighthq/spring/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpringConfig extends Entity {
  declare readonly raw: SpringConfigRaw;

  constructor(raw: SpringConfigRaw) {
    super(raw);
  }

  /**
   * Builds a `SpringConfig` from the designer-intuitive `frequency` (Hz) and `dampingRatio`
   * (0 undamped, <1 underdamped/overshoots, 1 critical/fastest-no-overshoot, >1 overdamped). This is
   * the primary constructor; use `createSpringConfigFromPhysical` when starting from raw physics.
   */
  static create(frequency: number, dampingRatio: number): SpringConfig {
    return new SpringConfig(createSpringConfig(frequency, dampingRatio));
  }

  /**
   * Builds a `SpringConfig` from a physical spring: `stiffness` (k), `damping` (c), and `mass` (m).
   * Converts to the mass-independent form via `frequency = sqrt(k / m) / TAU` and
   * `dampingRatio = c / (2 * sqrt(k * m))`, the standard undamped-natural-frequency and
   * damping-ratio identities. Expects positive `stiffness` and `mass`.
   */
  static createFromPhysical(stiffness: number, damping: number, mass: number): SpringConfig {
    return SpringConfig.from(createSpringConfigFromPhysical(stiffness, damping, mass));
  }

  static override from(raw: SpringConfigRaw): SpringConfig {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpringConfig(raw);
    if (wrapper instanceof SpringConfig) return wrapper;
    throw new TypeError('Cannot create SpringConfig: the entity already has a different wrapper');
  }

  get dampingRatio(): number {
    return this.raw.dampingRatio;
  }

  set dampingRatio(value: number) {
    this.raw.dampingRatio = value;
  }

  get frequency(): number {
    return this.raw.frequency;
  }

  set frequency(value: number) {
    this.raw.frequency = value;
  }
}
