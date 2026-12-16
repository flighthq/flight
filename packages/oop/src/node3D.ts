import type { Kind } from '@flighthq/entity/contract';
import type {
  AabbLike,
  FrustumLike,
  Matrix4Like,
  Quaternion as QuaternionRaw,
  Transform3DLike,
  Vector3 as Vector3Raw,
  Vector3Like,
} from '@flighthq/geometry/contract';
import type { Material3D as Material3DRaw } from '@flighthq/materials/contract';
import {
  convertNodeVector3GlobalToLocal,
  convertNodeVector3LocalToGlobal,
  ensureNodeLocalMatrix4,
  ensureNodeWorldMatrix4,
  getNodeLocalMatrix4,
  getNodeTransform3D,
  getNodeWorldMatrix4,
  isNodeLocalMatrix4Detached,
  setNodeLocalMatrix4,
  setNodeTransform3D,
  syncNodeTransform3DFromMatrix4,
} from '@flighthq/node/contract';
import type { Node3D as Node3DRaw } from '@flighthq/scene3d/contract';
import {
  Node3DKind,
  cloneNode3DSubtree,
  createNode3D,
  cullNode3DByFrustum,
  disposeNode3D,
  enableNode3DSignals,
  getNode3DSignals,
  getNode3DWorldAlpha,
  getNode3DWorldBounds,
  setNode3DAlpha,
  setNode3DLookAt,
} from '@flighthq/scene3d/contract';

import type { Aabb } from './aabb.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Frustum } from './frustum.ts';
import type { Matrix4 } from './matrix4.ts';
import { Node } from './node.ts';
import { NodeSignals } from './nodeSignals.ts';
import { Quaternion } from './quaternion.ts';
import type { Transform3D } from './transform3D.ts';
import { Vector3 } from './vector3.ts';

export class Node3D extends Node {
  static {
    registerEntityClass(Node3DKind, Node3D);
  }

  declare readonly raw: Node3DRaw;

  constructor(raw: Node3DRaw = createNode3D()) {
    super(raw);
  }

  static create(kind?: Kind): Node3D {
    return new Node3D(createNode3D(kind));
  }

  static override from(raw: Node3DRaw): Node3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Node3D ? (new Class(raw) as Node3D) : new Node3D(raw);
    }
    if (wrapper instanceof Node3D) return wrapper;
    throw new TypeError('Cannot create Node3D: the entity already has a different wrapper');
  }

  get alpha(): number {
    return this.raw.alpha;
  }

  set alpha(alpha: number) {
    setNode3DAlpha(this.raw, alpha);
  }

  get localMatrix4(): Readonly<Matrix4Like> {
    return getNodeLocalMatrix4(this.raw);
  }

  set localMatrix4(source: Matrix4 | Readonly<Matrix4Like>) {
    setNodeLocalMatrix4(this.raw, source instanceof Entity ? source.raw : source);
  }

  get position(): Vector3 {
    const raw = this.raw.position;
    return Vector3.from(raw);
  }

  set position(value: Vector3 | Vector3Raw) {
    this.raw.position = value instanceof Entity ? value.raw : value;
  }

  get rotation(): Quaternion {
    const raw = this.raw.rotation;
    return Quaternion.from(raw);
  }

  set rotation(value: Quaternion | QuaternionRaw) {
    this.raw.rotation = value instanceof Entity ? value.raw : value;
  }

  get scale(): Vector3 {
    const raw = this.raw.scale;
    return Vector3.from(raw);
  }

  set scale(value: Vector3 | Vector3Raw) {
    this.raw.scale = value instanceof Entity ? value.raw : value;
  }

  get signals(): NodeSignals | null {
    const raw = getNode3DSignals(this.raw);
    return raw === null || raw === undefined ? raw : NodeSignals.from(raw);
  }

  get visible(): boolean {
    return this.raw.visible;
  }

  set visible(value: boolean) {
    this.raw.visible = value;
  }

  get worldAlpha(): number {
    return getNode3DWorldAlpha(this.raw);
  }

  get worldMatrix4(): Readonly<Matrix4Like> {
    return getNodeWorldMatrix4(this.raw);
  }

  cloneSubtree(materialOverride?: ((material: Material3DRaw | null) => Material3DRaw | null) | null): Node3D {
    return Node3D.from(cloneNode3DSubtree(this.raw, materialOverride));
  }

  convertVector3GlobalToLocal(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    convertNodeVector3GlobalToLocal(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  convertVector3LocalToGlobal(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    convertNodeVector3LocalToGlobal(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  cullByFrustum(frustum: Frustum | Readonly<FrustumLike>, out: Node3DRaw[]): void {
    cullNode3DByFrustum(out, this.raw, frustum instanceof Entity ? frustum.raw : frustum);
  }

  override dispose(): void {
    disposeNode3D(this.raw);
  }

  enableSignals(): NodeSignals {
    return NodeSignals.from(enableNode3DSignals(this.raw));
  }

  ensureLocalMatrix4(): void {
    ensureNodeLocalMatrix4(this.raw);
  }

  ensureWorldMatrix4(): void {
    ensureNodeWorldMatrix4(this.raw);
  }

  getTransform3D(out: Transform3D | Transform3DLike): void {
    getNodeTransform3D(out instanceof Entity ? out.raw : out, this.raw);
  }

  getWorldBounds(out: Aabb | AabbLike): void {
    getNode3DWorldBounds(out instanceof Entity ? out.raw : out, this.raw);
  }

  isLocalMatrix4Detached(): boolean {
    return isNodeLocalMatrix4Detached(this.raw);
  }

  setLookAt(
    eye: Vector3 | Readonly<Vector3Like>,
    target: Vector3 | Readonly<Vector3Like>,
    up: Vector3 | Readonly<Vector3Like>,
  ): void {
    setNode3DLookAt(
      this.raw,
      eye instanceof Entity ? eye.raw : eye,
      target instanceof Entity ? target.raw : target,
      up instanceof Entity ? up.raw : up,
    );
  }

  setTransform3D(source: Transform3D | Readonly<Transform3DLike>): void {
    setNodeTransform3D(this.raw, source instanceof Entity ? source.raw : source);
  }

  syncTransform3DFromMatrix4(): void {
    syncNodeTransform3DFromMatrix4(this.raw);
  }
}
