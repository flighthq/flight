import type {
  CollisionAabb3D,
  CollisionContactManifold3D as CollisionContactManifold3DRaw,
  CollisionRaycastHit3D as CollisionRaycastHit3DRaw,
  CollisionShape3D,
  CollisionTestStatus,
  CollisionTimeOfImpact3D as CollisionTimeOfImpact3DRaw,
  CollisionTriangleMesh3D as CollisionTriangleMesh3DRaw,
} from '@flighthq/collision/contract';
import {
  collideCollisionTriangleMesh3D,
  createCollisionTriangleMesh3D,
  getCollisionTriangleMeshValidationStatus3D,
  invalidateCollisionTriangleMesh3D,
  raycastCollisionTriangleMesh3D,
  sweepCollisionTriangleMesh3D,
  writeCollisionTriangleMeshBounds3D,
} from '@flighthq/collision/contract';

import type { CollisionContactManifold3D } from './collisionContactManifold3D.ts';
import type { CollisionRaycastHit3D } from './collisionRaycastHit3D.ts';
import type { CollisionTimeOfImpact3D } from './collisionTimeOfImpact3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CollisionTriangleMesh3D extends Entity {
  declare readonly raw: CollisionTriangleMesh3DRaw;

  constructor(raw: CollisionTriangleMesh3DRaw) {
    super(raw);
  }

  static create(points: readonly number[], indices: readonly number[]): CollisionTriangleMesh3D {
    return new CollisionTriangleMesh3D(createCollisionTriangleMesh3D(points, indices));
  }

  static override from(raw: CollisionTriangleMesh3DRaw): CollisionTriangleMesh3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CollisionTriangleMesh3D
        ? (new Class(raw) as CollisionTriangleMesh3D)
        : new CollisionTriangleMesh3D(raw);
    }
    if (wrapper instanceof CollisionTriangleMesh3D) return wrapper;
    throw new TypeError('Cannot create CollisionTriangleMesh3D: the entity already has a different wrapper');
  }

  get indices(): number[] {
    return this.raw.indices;
  }

  set indices(value: number[]) {
    this.raw.indices = value;
  }

  get kind(): 'triangle-mesh' {
    return this.raw.kind;
  }

  set kind(value: 'triangle-mesh') {
    this.raw.kind = value;
  }

  get meshValidationStatus3D(): CollisionTestStatus | null {
    return getCollisionTriangleMeshValidationStatus3D(this.raw);
  }

  get points(): number[] {
    return this.raw.points;
  }

  set points(value: number[]) {
    this.raw.points = value;
  }

  get rotationW(): number {
    return this.raw.rotationW;
  }

  set rotationW(value: number) {
    this.raw.rotationW = value;
  }

  get rotationX(): number {
    return this.raw.rotationX;
  }

  set rotationX(value: number) {
    this.raw.rotationX = value;
  }

  get rotationY(): number {
    return this.raw.rotationY;
  }

  set rotationY(value: number) {
    this.raw.rotationY = value;
  }

  get rotationZ(): number {
    return this.raw.rotationZ;
  }

  set rotationZ(value: number) {
    this.raw.rotationZ = value;
  }

  get version(): number {
    return this.raw.version;
  }

  set version(value: number) {
    this.raw.version = value;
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

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }

  collide(
    convex: Readonly<CollisionShape3D>,
    out: CollisionContactManifold3D | CollisionContactManifold3DRaw,
  ): boolean {
    return collideCollisionTriangleMesh3D(convex, this.raw, out instanceof Entity ? out.raw : out);
  }

  invalidate(): void {
    invalidateCollisionTriangleMesh3D(this.raw);
  }

  raycast(
    originX: number,
    originY: number,
    originZ: number,
    directionX: number,
    directionY: number,
    directionZ: number,
    out: CollisionRaycastHit3D | CollisionRaycastHit3DRaw,
    maxFraction?: number,
  ): boolean {
    return raycastCollisionTriangleMesh3D(
      this.raw,
      originX,
      originY,
      originZ,
      directionX,
      directionY,
      directionZ,
      out instanceof Entity ? out.raw : out,
      maxFraction,
    );
  }

  sweep(
    convex: Readonly<CollisionShape3D>,
    deltaX: number,
    deltaY: number,
    deltaZ: number,
    out: CollisionTimeOfImpact3D | CollisionTimeOfImpact3DRaw,
    maxFraction?: number,
  ): boolean {
    return sweepCollisionTriangleMesh3D(
      convex,
      deltaX,
      deltaY,
      deltaZ,
      this.raw,
      out instanceof Entity ? out.raw : out,
      maxFraction,
    );
  }

  writeMeshBounds3D(out: CollisionAabb3D): void {
    writeCollisionTriangleMeshBounds3D(this.raw, out);
  }
}
