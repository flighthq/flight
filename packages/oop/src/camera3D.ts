import type {
  Camera3D as Camera3DRaw,
  Camera3DOptions,
  Camera3DViewExplanation,
  Projection,
} from '@flighthq/camera/contract';
import {
  configureDirectionalShadowCamera3D,
  configureDirectionalShadowCamera3DTightFit,
  createCamera3D,
  explainCamera3DView,
  getCamera3DForward,
  getCamera3DFrustum,
  getCamera3DFrustumCorners,
  getCamera3DInverseViewProjectionMatrix4,
  getCamera3DLinearDepth,
  getCamera3DPosition,
  getCamera3DRayThroughBoundingSphere,
  getCamera3DRight,
  getCamera3DScreenToWorldRay,
  getCamera3DUp,
  getCamera3DViewProjectionMatrix4,
  getCamera3DViewSpaceZ,
  getCamera3DWorldToScreen,
  getCubeCaptureFaceCamera3D,
  isBoxInCamera3DFrustum,
  isPointInCamera3DFrustum,
  isSphereInCamera3DFrustum,
  reflectCamera3DByPlane,
  setCamera3DAspect,
  setCamera3DJitter,
  setCamera3DViewMatrix4FromLookAt,
  setCamera3DViewMatrix4FromMatrix4,
  updateCamera3DInverseViewProjection,
} from '@flighthq/camera/contract';
import type {
  AabbLike,
  BoundingSphereLike,
  FrustumLike,
  Matrix4 as Matrix4Raw,
  Matrix4Like,
  Plane as PlaneRaw,
  PlaneLike,
  Ray3DLike,
  Vector2 as Vector2Raw,
  Vector3Like,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Frustum } from './frustum.ts';
import { Matrix4 } from './matrix4.ts';
import { Plane } from './plane.ts';
import type { Ray3D } from './ray3D.ts';
import { Vector2 } from './vector2.ts';
import type { Vector3 } from './vector3.ts';

export class Camera3D extends Entity {
  declare readonly raw: Camera3DRaw;

  constructor(raw: Camera3DRaw) {
    super(raw);
  }

  static create(opts: Readonly<Camera3DOptions>): Camera3D {
    return new Camera3D(createCamera3D(opts));
  }

  static override from(raw: Camera3DRaw): Camera3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Camera3D(raw);
    if (wrapper instanceof Camera3D) return wrapper;
    throw new TypeError('Cannot create Camera3D: the entity already has a different wrapper');
  }

  get far(): number {
    return this.raw.far;
  }

  set far(value: number) {
    this.raw.far = value;
  }

  get inverseViewProjection(): Matrix4 {
    const raw = this.raw.inverseViewProjection;
    return Matrix4.from(raw);
  }

  set inverseViewProjection(value: Matrix4 | Matrix4Raw) {
    this.raw.inverseViewProjection = value instanceof Entity ? value.raw : value;
  }

  get jitter(): Vector2 {
    const raw = this.raw.jitter;
    return Vector2.from(raw);
  }

  set jitter(value: Vector2 | Vector2Raw) {
    this.raw.jitter = value instanceof Entity ? value.raw : value;
  }

  get near(): number {
    return this.raw.near;
  }

  set near(value: number) {
    this.raw.near = value;
  }

  get nearClipPlane(): Plane | null {
    const raw = this.raw.nearClipPlane;
    return raw === null || raw === undefined ? raw : Plane.from(raw);
  }

  set nearClipPlane(value: Plane | PlaneRaw | null) {
    this.raw.nearClipPlane = value instanceof Entity ? value.raw : value;
  }

  get projection(): Projection {
    return this.raw.projection;
  }

  set projection(value: Projection) {
    this.raw.projection = value;
  }

  get view(): Matrix4 {
    const raw = this.raw.view;
    return Matrix4.from(raw);
  }

  set view(value: Matrix4 | Matrix4Raw) {
    this.raw.view = value instanceof Entity ? value.raw : value;
  }

  configureDirectionalShadow(
    lightDirection: Vector3 | Readonly<Vector3Like>,
    sceneBounds: Aabb | Readonly<AabbLike>,
  ): void {
    configureDirectionalShadowCamera3D(
      this.raw,
      lightDirection instanceof Entity ? lightDirection.raw : lightDirection,
      sceneBounds instanceof Entity ? sceneBounds.raw : sceneBounds,
    );
  }

  configureDirectionalShadowTightFit(
    lightDirection: Vector3 | Readonly<Vector3Like>,
    worldBounds: Aabb | Readonly<AabbLike>,
    padding?: number,
  ): void {
    configureDirectionalShadowCamera3DTightFit(
      this.raw,
      lightDirection instanceof Entity ? lightDirection.raw : lightDirection,
      worldBounds instanceof Entity ? worldBounds.raw : worldBounds,
      padding,
    );
  }

  explainView(): Camera3DViewExplanation {
    return explainCamera3DView(this.raw);
  }

  getCubeCaptureFace(position: Vector3 | Readonly<Vector3Like>, face: number): this {
    getCubeCaptureFaceCamera3D(this.raw, position instanceof Entity ? position.raw : position, face);
    return this;
  }

  getForward(out: Vector3 | Vector3Like): void {
    getCamera3DForward(out instanceof Entity ? out.raw : out, this.raw);
  }

  getFrustum(aspect: number, out: Frustum | FrustumLike): void {
    getCamera3DFrustum(out instanceof Entity ? out.raw : out, this.raw, aspect);
  }

  getFrustumCorners(
    aspect: number,
    out: [Vector3Like, Vector3Like, Vector3Like, Vector3Like, Vector3Like, Vector3Like, Vector3Like, Vector3Like],
  ): boolean {
    return getCamera3DFrustumCorners(out, this.raw, aspect);
  }

  getInverseViewProjectionMatrix4(aspect: number, out: Matrix4 | Matrix4Like): boolean {
    return getCamera3DInverseViewProjectionMatrix4(out instanceof Entity ? out.raw : out, this.raw, aspect);
  }

  /**
   * Converts a raw NDC depth value (ndcZ in [-1, 1]) to a linear view-space Z (TS
   * `getCamera3DLinearDepth`). Negative values are in front of the camera. Returns 0 for a degenerate
   * clip range or denominator.
   */
  getLinearDepth(ndcZ: number): number {
    return getCamera3DLinearDepth(this.raw, ndcZ);
  }

  getPosition(out: Vector3 | Vector3Like): void {
    getCamera3DPosition(out instanceof Entity ? out.raw : out, this.raw);
  }

  getRayThroughBoundingSphere(
    sphere: BoundingSphere | Readonly<BoundingSphereLike>,
    aspect: number,
    out: Ray3D | Ray3DLike,
  ): boolean {
    return getCamera3DRayThroughBoundingSphere(
      out instanceof Entity ? out.raw : out,
      this.raw,
      sphere instanceof Entity ? sphere.raw : sphere,
      aspect,
    );
  }

  getRight(out: Vector3 | Vector3Like): void {
    getCamera3DRight(out instanceof Entity ? out.raw : out, this.raw);
  }

  getScreenToWorldRay(ndcX: number, ndcY: number, aspect: number, out: Ray3D | Ray3DLike): boolean {
    return getCamera3DScreenToWorldRay(out instanceof Entity ? out.raw : out, this.raw, ndcX, ndcY, aspect);
  }

  getUp(out: Vector3 | Vector3Like): void {
    getCamera3DUp(out instanceof Entity ? out.raw : out, this.raw);
  }

  getViewProjectionMatrix4(aspect: number, out: Matrix4 | Matrix4Like): void {
    getCamera3DViewProjectionMatrix4(out instanceof Entity ? out.raw : out, this.raw, aspect);
  }

  /**
   * Converts a raw NDC depth value to a positive linear depth in [near, far] (TS
   * `getCamera3DViewSpaceZ`).
   */
  getViewSpaceZ(ndcZ: number): number {
    return getCamera3DViewSpaceZ(this.raw, ndcZ);
  }

  getWorldToScreen(worldPoint: Vector3 | Readonly<Vector3Like>, aspect: number, out: Vector3 | Vector3Like): boolean {
    return getCamera3DWorldToScreen(
      out instanceof Entity ? out.raw : out,
      this.raw,
      worldPoint instanceof Entity ? worldPoint.raw : worldPoint,
      aspect,
    );
  }

  isBoxInFrustum(aabb: Aabb | Readonly<AabbLike>, aspect: number): boolean {
    return isBoxInCamera3DFrustum(this.raw, aabb instanceof Entity ? aabb.raw : aabb, aspect);
  }

  isPointInFrustum(point: Vector3 | Readonly<Vector3Like>, aspect: number): boolean {
    return isPointInCamera3DFrustum(this.raw, point instanceof Entity ? point.raw : point, aspect);
  }

  isSphereInFrustum(sphere: BoundingSphere | Readonly<BoundingSphereLike>, aspect: number): boolean {
    return isSphereInCamera3DFrustum(this.raw, sphere instanceof Entity ? sphere.raw : sphere, aspect);
  }

  reflectByPlane(plane: Plane | Readonly<PlaneLike>, out: Camera3D = this): Camera3D {
    reflectCamera3DByPlane(out.raw, this.raw, plane instanceof Entity ? plane.raw : plane);
    return out;
  }

  setAspect(aspect: number): void {
    setCamera3DAspect(this.raw, aspect);
  }

  setJitter(x: number, y: number): void {
    setCamera3DJitter(this.raw, x, y);
  }

  setViewMatrix4FromLookAt(
    eye: Vector3 | Readonly<Vector3Like>,
    target: Vector3 | Readonly<Vector3Like>,
    up: Vector3 | Readonly<Vector3Like>,
  ): void {
    setCamera3DViewMatrix4FromLookAt(
      this.raw,
      eye instanceof Entity ? eye.raw : eye,
      target instanceof Entity ? target.raw : target,
      up instanceof Entity ? up.raw : up,
    );
  }

  setViewMatrix4FromMatrix4(view: Matrix4 | Readonly<Matrix4Like>): void {
    setCamera3DViewMatrix4FromMatrix4(this.raw, view instanceof Entity ? view.raw : view);
  }

  updateInverseViewProjection(aspect: number): boolean {
    return updateCamera3DInverseViewProjection(this.raw, aspect);
  }
}
