import type { Camera2D as Camera2DRaw, Camera2DOptions } from '@flighthq/camera/contract';
import {
  createCamera2D,
  getCamera2DParallaxPoint,
  getCamera2DViewMatrix,
  getCamera2DVisibleBounds,
  projectCamera2DPoint,
  setCamera2DLookAt,
  unprojectCamera2DPoint,
  zoomCamera2DAtScreenPoint,
} from '@flighthq/camera/contract';
import type { MatrixLike, RectangleLike, Vector2Like } from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Rectangle } from './rectangle.ts';
import type { Vector2 } from './vector2.ts';

export class Camera2D extends Entity {
  declare readonly raw: Camera2DRaw;

  constructor(raw: Camera2DRaw = createCamera2D()) {
    super(raw);
  }

  static create(options?: Readonly<Camera2DOptions>): Camera2D {
    return new Camera2D(createCamera2D(options));
  }

  static override from(raw: Camera2DRaw): Camera2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Camera2D(raw);
    if (wrapper instanceof Camera2D) return wrapper;
    throw new TypeError('Cannot create Camera2D: the entity already has a different wrapper');
  }

  get rotation(): number {
    return this.raw.rotation;
  }

  set rotation(value: number) {
    this.raw.rotation = value;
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

  get zoom(): number {
    return this.raw.zoom;
  }

  set zoom(value: number) {
    this.raw.zoom = value;
  }

  getParallaxPoint(viewportWidth: number, viewportHeight: number, factor: number, out: Vector2 | Vector2Like): void {
    getCamera2DParallaxPoint(this.raw, viewportWidth, viewportHeight, factor, out instanceof Entity ? out.raw : out);
  }

  getViewMatrix(viewportWidth: number, viewportHeight: number, out: Matrix | MatrixLike): void {
    getCamera2DViewMatrix(this.raw, viewportWidth, viewportHeight, out instanceof Entity ? out.raw : out);
  }

  getVisibleBounds(viewportWidth: number, viewportHeight: number, out: Rectangle | RectangleLike): void {
    getCamera2DVisibleBounds(this.raw, viewportWidth, viewportHeight, out instanceof Entity ? out.raw : out);
  }

  projectPoint(
    viewportWidth: number,
    viewportHeight: number,
    worldX: number,
    worldY: number,
    out: Vector2 | Vector2Like,
  ): void {
    projectCamera2DPoint(
      this.raw,
      viewportWidth,
      viewportHeight,
      worldX,
      worldY,
      out instanceof Entity ? out.raw : out,
    );
  }

  setLookAt(x: number, y: number): void {
    setCamera2DLookAt(this.raw, x, y);
  }

  unprojectPoint(
    viewportWidth: number,
    viewportHeight: number,
    screenX: number,
    screenY: number,
    out: Vector2 | Vector2Like,
  ): void {
    unprojectCamera2DPoint(
      this.raw,
      viewportWidth,
      viewportHeight,
      screenX,
      screenY,
      out instanceof Entity ? out.raw : out,
    );
  }

  zoomAtScreenPoint(
    viewportWidth: number,
    viewportHeight: number,
    screenX: number,
    screenY: number,
    zoom: number,
  ): void {
    zoomCamera2DAtScreenPoint(this.raw, viewportWidth, viewportHeight, screenX, screenY, zoom);
  }
}
