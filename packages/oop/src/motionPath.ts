import type { Vector2Like } from '@flighthq/geometry/contract';
import type {
  MotionPath as MotionPathRaw,
  MotionPathDirection,
  MotionPathLoopMode,
} from '@flighthq/motionpath/contract';
import {
  createMotionPath,
  getMotionPathHeading,
  getMotionPathPosition,
  getMotionPathProgress,
  isMotionPathAtEnd,
  setMotionPathDirection,
  setMotionPathDistance,
  setMotionPathProgress,
  updateMotionPath,
} from '@flighthq/motionpath/contract';
import type { Path as PathRaw } from '@flighthq/path/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Path } from './path.ts';
import type { Vector2 } from './vector2.ts';

export class MotionPath extends Entity {
  declare readonly raw: MotionPathRaw;

  constructor(raw: MotionPathRaw) {
    super(raw);
  }

  /**
   * Allocates a motion-path marker at the start of `path` (TS `createMotionPath`): distance 0,
   * direction forward. `speed` is the traversal rate (a magnitude, path units per
   * `updateMotionPath` delta-time unit),
   * `loopMode` the end behavior. The path arc length is measured once with
   * `getPathLength(path, tolerance)` and cached in `length`; `tolerance` is the curve-flattening
   * tolerance forwarded to that measurement. The path handle is retained, not copied.
   */
  static create(path: Path | PathRaw, speed?: number, loopMode?: MotionPathLoopMode, tolerance?: number): MotionPath {
    return new MotionPath(createMotionPath(path instanceof Entity ? path.raw : path, speed, loopMode, tolerance));
  }

  static override from(raw: MotionPathRaw): MotionPath {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MotionPath(raw);
    if (wrapper instanceof MotionPath) return wrapper;
    throw new TypeError('Cannot create MotionPath: the entity already has a different wrapper');
  }

  get direction(): MotionPathDirection {
    return this.raw.direction;
  }

  /**
   * Sets the traversal direction without changing the distance (TS `setMotionPathDirection`).
   */
  set direction(direction: MotionPathDirection) {
    setMotionPathDirection(this.raw, direction);
  }

  get distance(): number {
    return this.raw.distance;
  }

  /**
   * Seeks the marker to an absolute arc-length distance, clamping to `[0, length]` (TS
   * `setMotionPathDistance`). Direction and speed are unchanged.
   */
  set distance(distance: number) {
    setMotionPathDistance(this.raw, distance);
  }

  /**
   * Returns the marker's heading angle in radians — `atan2(tangentY, tangentX)` of the path tangent
   * at the current distance (TS `getMotionPathHeading`). An empty/degenerate path falls back to the
   * path tangent's `(1, 0)` default, giving a heading of 0.
   */
  get heading(): number {
    return getMotionPathHeading(this.raw);
  }

  get length(): number {
    return this.raw.length;
  }

  set length(value: number) {
    this.raw.length = value;
  }

  get loopMode(): MotionPathLoopMode {
    return this.raw.loopMode;
  }

  set loopMode(value: MotionPathLoopMode) {
    this.raw.loopMode = value;
  }

  get path(): Path {
    const raw = this.raw.path;
    return Path.from(raw);
  }

  set path(value: Path | PathRaw) {
    this.raw.path = value instanceof Entity ? value.raw : value;
  }

  /**
   * Returns the marker's normalized progress `distance / length` in `[0, 1]` (TS
   * `getMotionPathProgress`). A zero-length path reports 0.
   */
  get progress(): number {
    return getMotionPathProgress(this.raw);
  }

  /**
   * Seeks the marker to a normalized progress, clamping `t` to `[0, 1]` and setting
   * `distance = t * length` (TS `setMotionPathProgress`). Direction and speed are unchanged.
   */
  set progress(t: number) {
    setMotionPathProgress(this.raw, t);
  }

  get speed(): number {
    return this.raw.speed;
  }

  set speed(value: number) {
    this.raw.speed = value;
  }

  /**
   * Samples the marker's current world position and unit tangent into `pointOut` and `tangentOut`
   * (TS `getMotionPathPosition`). Returns false for an empty/degenerate path, in which case the point
   * output is left unchanged.
   */
  getPosition(pointOut: Vector2 | Vector2Like, tangentOut: Vector2 | Vector2Like): boolean {
    return getMotionPathPosition(
      this.raw,
      pointOut instanceof Entity ? pointOut.raw : pointOut,
      tangentOut instanceof Entity ? tangentOut.raw : tangentOut,
    );
  }

  /**
   * True when the marker sits at the terminal edge for its current direction (TS
   * `isMotionPathAtEnd`).
   */
  isAtEnd(): boolean {
    return isMotionPathAtEnd(this.raw);
  }

  /**
   * Advances the marker by `deltaTime` milliseconds: moves `speed * deltaTime` path units along the
   * current direction, then resolves the loop mode (TS `updateMotionPath`). A non-positive delta or a
   * zero-length path is a no-op. All inputs are read before any write.
   */
  update(deltaTime: number): void {
    updateMotionPath(this.raw, deltaTime);
  }
}
