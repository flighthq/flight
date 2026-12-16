import type { Ray3D as Ray3DRaw, Vector2Like, Vector3Like } from '@flighthq/geometry/contract';
import type { Mesh } from '@flighthq/meshgeometry/contract';
import type { Scene3DHit as Scene3DHitRaw } from '@flighthq/picking/contract';
import {
  createScene3DHit,
  getScene3DHitMaterial,
  getScene3DHitSubsetIndex,
  getScene3DHitUv0,
  getScene3DHitVertexNormal,
  getScene3DHitVertexTangent,
  isScene3DHitFrontFacing,
} from '@flighthq/picking/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Material } from './material.ts';
import type { Ray3D } from './ray3D.ts';
import type { Vector2 } from './vector2.ts';
import type { Vector3 } from './vector3.ts';

export class Scene3DHit extends Entity {
  declare readonly raw: Scene3DHitRaw;

  constructor(raw: Scene3DHitRaw = createScene3DHit()) {
    super(raw);
  }

  static create(): Scene3DHit {
    return new Scene3DHit(createScene3DHit());
  }

  static override from(raw: Scene3DHitRaw): Scene3DHit {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene3DHit(raw);
    if (wrapper instanceof Scene3DHit) return wrapper;
    throw new TypeError('Cannot create Scene3DHit: the entity already has a different wrapper');
  }

  get distance(): number {
    return this.raw.distance;
  }

  set distance(value: number) {
    this.raw.distance = value;
  }

  get material(): Material | null {
    const raw = getScene3DHitMaterial(this.raw);
    return raw === null || raw === undefined ? raw : Material.from(raw);
  }

  get node(): Mesh | null {
    return this.raw.node;
  }

  set node(value: Mesh | null) {
    this.raw.node = value;
  }

  get normalX(): number {
    return this.raw.normalX;
  }

  set normalX(value: number) {
    this.raw.normalX = value;
  }

  get normalY(): number {
    return this.raw.normalY;
  }

  set normalY(value: number) {
    this.raw.normalY = value;
  }

  get normalZ(): number {
    return this.raw.normalZ;
  }

  set normalZ(value: number) {
    this.raw.normalZ = value;
  }

  get pointX(): number {
    return this.raw.pointX;
  }

  set pointX(value: number) {
    this.raw.pointX = value;
  }

  get pointY(): number {
    return this.raw.pointY;
  }

  set pointY(value: number) {
    this.raw.pointY = value;
  }

  get pointZ(): number {
    return this.raw.pointZ;
  }

  set pointZ(value: number) {
    this.raw.pointZ = value;
  }

  get subsetIndex(): number {
    return getScene3DHitSubsetIndex(this.raw);
  }

  get triangleIndex(): number {
    return this.raw.triangleIndex;
  }

  set triangleIndex(value: number) {
    this.raw.triangleIndex = value;
  }

  get u(): number {
    return this.raw.u;
  }

  set u(value: number) {
    this.raw.u = value;
  }

  get v(): number {
    return this.raw.v;
  }

  set v(value: number) {
    this.raw.v = value;
  }

  get w(): number {
    return this.raw.w;
  }

  set w(value: number) {
    this.raw.w = value;
  }

  getUv0(out: Vector2 | Vector2Like): boolean {
    return getScene3DHitUv0(out instanceof Entity ? out.raw : out, this.raw);
  }

  getVertexNormal(out: Vector3 | Vector3Like): boolean {
    return getScene3DHitVertexNormal(out instanceof Entity ? out.raw : out, this.raw);
  }

  getVertexTangent(out: { w: number; x: number; y: number; z: number }): boolean {
    return getScene3DHitVertexTangent(out, this.raw);
  }

  isFrontFacing(ray: Ray3D | Readonly<Ray3DRaw>): boolean {
    return isScene3DHitFrontFacing(this.raw, ray instanceof Entity ? ray.raw : ray);
  }
}
