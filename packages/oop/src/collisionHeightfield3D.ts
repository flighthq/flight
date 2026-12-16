import type {
  CollisionAabb3D,
  CollisionContactManifold3D as CollisionContactManifold3DRaw,
  CollisionHeightfield3D as CollisionHeightfield3DRaw,
  CollisionRaycastHit3D as CollisionRaycastHit3DRaw,
  CollisionShape3D,
  CollisionTestStatus,
  CollisionTimeOfImpact3D as CollisionTimeOfImpact3DRaw,
} from '@flighthq/collision/contract';
import {
  collideCollisionHeightfield3D,
  createCollisionHeightfield3D,
  getCollisionHeightfieldValidationStatus3D,
  invalidateCollisionHeightfield3D,
  raycastCollisionHeightfield3D,
  sweepCollisionHeightfield3D,
  writeCollisionHeightfieldBounds3D,
} from '@flighthq/collision/contract';

import type { CollisionContactManifold3D } from './collisionContactManifold3D.ts';
import type { CollisionRaycastHit3D } from './collisionRaycastHit3D.ts';
import type { CollisionTimeOfImpact3D } from './collisionTimeOfImpact3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CollisionHeightfield3D extends Entity {
  declare readonly raw: CollisionHeightfield3DRaw;

  constructor(raw: CollisionHeightfield3DRaw) {
    super(raw);
  }

  static create(
    columns: number,
    rows: number,
    heights: readonly number[],
    cellSizeX?: number,
    cellSizeZ?: number,
  ): CollisionHeightfield3D {
    return new CollisionHeightfield3D(createCollisionHeightfield3D(columns, rows, heights, cellSizeX, cellSizeZ));
  }

  static override from(raw: CollisionHeightfield3DRaw): CollisionHeightfield3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CollisionHeightfield3D
        ? (new Class(raw) as CollisionHeightfield3D)
        : new CollisionHeightfield3D(raw);
    }
    if (wrapper instanceof CollisionHeightfield3D) return wrapper;
    throw new TypeError('Cannot create CollisionHeightfield3D: the entity already has a different wrapper');
  }

  get cellSizeX(): number {
    return this.raw.cellSizeX;
  }

  set cellSizeX(value: number) {
    this.raw.cellSizeX = value;
  }

  get cellSizeZ(): number {
    return this.raw.cellSizeZ;
  }

  set cellSizeZ(value: number) {
    this.raw.cellSizeZ = value;
  }

  get columns(): number {
    return this.raw.columns;
  }

  set columns(value: number) {
    this.raw.columns = value;
  }

  get heightfieldValidationStatus3D(): CollisionTestStatus | null {
    return getCollisionHeightfieldValidationStatus3D(this.raw);
  }

  get heights(): number[] {
    return this.raw.heights;
  }

  set heights(value: number[]) {
    this.raw.heights = value;
  }

  get kind(): 'heightfield' {
    return this.raw.kind;
  }

  set kind(value: 'heightfield') {
    this.raw.kind = value;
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

  get rows(): number {
    return this.raw.rows;
  }

  set rows(value: number) {
    this.raw.rows = value;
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
    return collideCollisionHeightfield3D(convex, this.raw, out instanceof Entity ? out.raw : out);
  }

  invalidate(): void {
    invalidateCollisionHeightfield3D(this.raw);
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
    return raycastCollisionHeightfield3D(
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
    return sweepCollisionHeightfield3D(
      convex,
      deltaX,
      deltaY,
      deltaZ,
      this.raw,
      out instanceof Entity ? out.raw : out,
      maxFraction,
    );
  }

  writeHeightfieldBounds3D(out: CollisionAabb3D): void {
    writeCollisionHeightfieldBounds3D(this.raw, out);
  }
}
