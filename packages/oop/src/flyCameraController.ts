import type {
  FlyCameraController as FlyCameraControllerRaw,
  FlyCameraControllerOptions,
} from '@flighthq/camera-controls/contract';
import {
  cloneFlyCameraController,
  copyFlyCameraController,
  createFlyCameraController,
  lookFlyCameraController,
  moveFlyCameraController,
  resetFlyCameraController,
  snapFlyCameraController,
  updateFlyCameraController,
} from '@flighthq/camera-controls/contract';
import type { Camera3D as Camera3DRaw } from '@flighthq/camera/contract';
import type { Vector3 as Vector3Raw } from '@flighthq/geometry/contract';

import type { Camera3D } from './camera3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { Vector3 } from './vector3.ts';

export class FlyCameraController extends Entity {
  declare readonly raw: FlyCameraControllerRaw;

  constructor(raw: FlyCameraControllerRaw = createFlyCameraController()) {
    super(raw);
  }

  static create(options?: Readonly<FlyCameraControllerOptions>): FlyCameraController {
    return new FlyCameraController(createFlyCameraController(options));
  }

  static override from(raw: FlyCameraControllerRaw): FlyCameraController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FlyCameraController(raw);
    if (wrapper instanceof FlyCameraController) return wrapper;
    throw new TypeError('Cannot create FlyCameraController: the entity already has a different wrapper');
  }

  get goalPitch(): number {
    return this.raw.goalPitch;
  }

  set goalPitch(value: number) {
    this.raw.goalPitch = value;
  }

  get goalYaw(): number {
    return this.raw.goalYaw;
  }

  set goalYaw(value: number) {
    this.raw.goalYaw = value;
  }

  get maxPitch(): number {
    return this.raw.maxPitch;
  }

  set maxPitch(value: number) {
    this.raw.maxPitch = value;
  }

  get minPitch(): number {
    return this.raw.minPitch;
  }

  set minPitch(value: number) {
    this.raw.minPitch = value;
  }

  get pitch(): number {
    return this.raw.pitch;
  }

  set pitch(value: number) {
    this.raw.pitch = value;
  }

  get position(): Vector3 {
    const raw = this.raw.position;
    return Vector3.from(raw);
  }

  set position(value: Vector3 | Vector3Raw) {
    this.raw.position = value instanceof Entity ? value.raw : value;
  }

  get smoothTime(): number {
    return this.raw.smoothTime;
  }

  set smoothTime(value: number) {
    this.raw.smoothTime = value;
  }

  get yaw(): number {
    return this.raw.yaw;
  }

  set yaw(value: number) {
    this.raw.yaw = value;
  }

  clone(): FlyCameraController {
    return FlyCameraController.from(cloneFlyCameraController(this.raw));
  }

  copy(out: FlyCameraController = this): FlyCameraController {
    copyFlyCameraController(out.raw, this.raw);
    return out;
  }

  look(deltaYaw: number, deltaPitch: number): void {
    lookFlyCameraController(this.raw, deltaYaw, deltaPitch);
  }

  move(forward: number, right: number, up: number): void {
    moveFlyCameraController(this.raw, forward, right, up);
  }

  reset(options?: Readonly<FlyCameraControllerOptions>): void {
    resetFlyCameraController(this.raw, options);
  }

  snap(): void {
    snapFlyCameraController(this.raw);
  }

  update(camera: Camera3D | Camera3DRaw, deltaTime: number): void {
    updateFlyCameraController(this.raw, camera instanceof Entity ? camera.raw : camera, deltaTime);
  }
}
