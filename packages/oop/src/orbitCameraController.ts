import type {
  OrbitCameraController as OrbitCameraControllerRaw,
  OrbitCameraControllerOptions,
} from '@flighthq/camera-controls/contract';
import {
  cloneOrbitCameraController,
  copyOrbitCameraController,
  createOrbitCameraController,
  dollyOrbitCameraController,
  frameOrbitCameraControllerToSphere,
  panOrbitCameraController,
  panOrbitCameraControllerInViewPlane,
  resetOrbitCameraController,
  rotateOrbitCameraController,
  snapOrbitCameraController,
  updateOrbitCameraController,
} from '@flighthq/camera-controls/contract';
import type { Camera3D as Camera3DRaw, Projection } from '@flighthq/camera/contract';
import type { BoundingSphereLike, Vector3 as Vector3Raw } from '@flighthq/geometry/contract';

import type { BoundingSphere } from './boundingSphere.ts';
import type { Camera3D } from './camera3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { Vector3 } from './vector3.ts';

export class OrbitCameraController extends Entity {
  declare readonly raw: OrbitCameraControllerRaw;

  constructor(raw: OrbitCameraControllerRaw = createOrbitCameraController()) {
    super(raw);
  }

  static create(options?: Readonly<OrbitCameraControllerOptions>): OrbitCameraController {
    return new OrbitCameraController(createOrbitCameraController(options));
  }

  static override from(raw: OrbitCameraControllerRaw): OrbitCameraController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new OrbitCameraController(raw);
    if (wrapper instanceof OrbitCameraController) return wrapper;
    throw new TypeError('Cannot create OrbitCameraController: the entity already has a different wrapper');
  }

  get azimuth(): number {
    return this.raw.azimuth;
  }

  set azimuth(value: number) {
    this.raw.azimuth = value;
  }

  get distance(): number {
    return this.raw.distance;
  }

  set distance(value: number) {
    this.raw.distance = value;
  }

  get goalAzimuth(): number {
    return this.raw.goalAzimuth;
  }

  set goalAzimuth(value: number) {
    this.raw.goalAzimuth = value;
  }

  get goalDistance(): number {
    return this.raw.goalDistance;
  }

  set goalDistance(value: number) {
    this.raw.goalDistance = value;
  }

  get goalPolar(): number {
    return this.raw.goalPolar;
  }

  set goalPolar(value: number) {
    this.raw.goalPolar = value;
  }

  get maxDistance(): number {
    return this.raw.maxDistance;
  }

  set maxDistance(value: number) {
    this.raw.maxDistance = value;
  }

  get maxPolar(): number {
    return this.raw.maxPolar;
  }

  set maxPolar(value: number) {
    this.raw.maxPolar = value;
  }

  get minDistance(): number {
    return this.raw.minDistance;
  }

  set minDistance(value: number) {
    this.raw.minDistance = value;
  }

  get minPolar(): number {
    return this.raw.minPolar;
  }

  set minPolar(value: number) {
    this.raw.minPolar = value;
  }

  get polar(): number {
    return this.raw.polar;
  }

  set polar(value: number) {
    this.raw.polar = value;
  }

  get smoothTime(): number {
    return this.raw.smoothTime;
  }

  set smoothTime(value: number) {
    this.raw.smoothTime = value;
  }

  get target(): Vector3 {
    const raw = this.raw.target;
    return Vector3.from(raw);
  }

  set target(value: Vector3 | Vector3Raw) {
    this.raw.target = value instanceof Entity ? value.raw : value;
  }

  clone(): OrbitCameraController {
    return OrbitCameraController.from(cloneOrbitCameraController(this.raw));
  }

  copy(out: OrbitCameraController = this): OrbitCameraController {
    copyOrbitCameraController(out.raw, this.raw);
    return out;
  }

  dolly(deltaDistance: number): void {
    dollyOrbitCameraController(this.raw, deltaDistance);
  }

  frameToSphere(
    projection: Projection,
    sphere: BoundingSphere | Readonly<BoundingSphereLike>,
    aspect: number,
    padding?: number,
  ): boolean {
    return frameOrbitCameraControllerToSphere(
      this.raw,
      projection,
      sphere instanceof Entity ? sphere.raw : sphere,
      aspect,
      padding,
    );
  }

  pan(deltaRight: number, deltaUp: number): void {
    panOrbitCameraController(this.raw, deltaRight, deltaUp);
  }

  panInViewPlane(deltaRight: number, deltaUp: number): void {
    panOrbitCameraControllerInViewPlane(this.raw, deltaRight, deltaUp);
  }

  reset(options?: Readonly<OrbitCameraControllerOptions>): void {
    resetOrbitCameraController(this.raw, options);
  }

  rotate(deltaAzimuth: number, deltaPolar: number): void {
    rotateOrbitCameraController(this.raw, deltaAzimuth, deltaPolar);
  }

  snap(): void {
    snapOrbitCameraController(this.raw);
  }

  update(camera: Camera3D | Camera3DRaw, deltaTime: number): void {
    updateOrbitCameraController(this.raw, camera instanceof Entity ? camera.raw : camera, deltaTime);
  }
}
