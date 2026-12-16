import type { Viewport as ViewportRaw, ViewportLike } from '@flighthq/node/contract';
import { createViewport, getViewportAspect } from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Viewport extends Entity {
  declare readonly raw: ViewportRaw;

  constructor(raw: ViewportRaw = createViewport()) {
    super(raw);
  }

  static create(obj?: Viewport | Readonly<ViewportLike>): Viewport {
    return new Viewport(createViewport(obj instanceof Entity ? obj.raw : obj));
  }

  static override from(raw: ViewportRaw): Viewport {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Viewport(raw);
    if (wrapper instanceof Viewport) return wrapper;
    throw new TypeError('Cannot create Viewport: the entity already has a different wrapper');
  }

  get aspect(): number {
    return getViewportAspect(this.raw);
  }

  get devicePixelRatio(): number {
    return this.raw.devicePixelRatio;
  }

  set devicePixelRatio(value: number) {
    this.raw.devicePixelRatio = value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }
}
