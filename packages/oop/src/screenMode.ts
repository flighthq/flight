import type { ScreenMode as ScreenModeRaw } from '@flighthq/screen/contract';
import { createScreenMode } from '@flighthq/screen/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScreenMode extends Entity {
  declare readonly raw: ScreenModeRaw;

  constructor(raw: ScreenModeRaw = createScreenMode()) {
    super(raw);
  }

  static create(): ScreenMode {
    return new ScreenMode(createScreenMode());
  }

  static override from(raw: ScreenModeRaw): ScreenMode {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScreenMode(raw);
    if (wrapper instanceof ScreenMode) return wrapper;
    throw new TypeError('Cannot create ScreenMode: the entity already has a different wrapper');
  }

  get colorDepth(): number {
    return this.raw.colorDepth;
  }

  set colorDepth(value: number) {
    this.raw.colorDepth = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get pixelFormat(): string {
    return this.raw.pixelFormat;
  }

  set pixelFormat(value: string) {
    this.raw.pixelFormat = value;
  }

  get refreshRate(): number {
    return this.raw.refreshRate;
  }

  set refreshRate(value: number) {
    this.raw.refreshRate = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }
}
