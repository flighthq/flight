import type { Camera3D as Camera3DRaw } from '@flighthq/camera/contract';
import type { Material3D as Material3DRaw } from '@flighthq/materials/contract';
import type { MeshGeometry as MeshGeometryRaw } from '@flighthq/meshgeometry/contract';
import type { Billboard as BillboardRaw, BillboardMode } from '@flighthq/scene3d/contract';
import {
  BillboardKind,
  createBillboard,
  enableBillboardSignals,
  getBillboardSignals,
  orientBillboardToCamera,
  orientScene3DBillboardsToCamera,
} from '@flighthq/scene3d/contract';

import type { Camera3D } from './camera3D.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { MeshGeometry } from './meshGeometry.ts';
import { Node3D } from './node3D.ts';
import { NodeSignals } from './nodeSignals.ts';

export class Billboard extends Node3D {
  static {
    registerEntityClass(BillboardKind, Billboard);
  }

  declare readonly raw: BillboardRaw;

  constructor(raw: BillboardRaw) {
    super(raw);
  }

  static createBillboard(geometry: MeshGeometry | MeshGeometryRaw, materials: (Material3DRaw | null)[]): Billboard {
    return new Billboard(createBillboard(geometry instanceof Entity ? geometry.raw : geometry, materials));
  }

  static override from(raw: BillboardRaw): Billboard {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Billboard
        ? (new Class(raw) as Billboard)
        : new Billboard(raw);
    }
    if (wrapper instanceof Billboard) return wrapper;
    throw new TypeError('Cannot create Billboard: the entity already has a different wrapper');
  }

  get geometry(): MeshGeometry {
    const raw = this.raw.geometry;
    return MeshGeometry.from(raw);
  }

  set geometry(value: MeshGeometry | MeshGeometryRaw) {
    this.raw.geometry = value instanceof Entity ? value.raw : value;
  }

  get materials(): (Material3DRaw | null)[] {
    return this.raw.materials;
  }

  set materials(value: (Material3DRaw | null)[]) {
    this.raw.materials = value;
  }

  get mode(): BillboardMode {
    return this.raw.mode;
  }

  set mode(value: BillboardMode) {
    this.raw.mode = value;
  }

  override enableSignals(): NodeSignals {
    return NodeSignals.from(enableBillboardSignals(this.raw));
  }

  getBillboardSignals(): NodeSignals | null {
    const raw = getBillboardSignals(this.raw);
    return raw === null || raw === undefined ? raw : NodeSignals.from(raw);
  }

  orientScene3DToCamera(camera: Camera3D | Readonly<Camera3DRaw>): boolean {
    return orientScene3DBillboardsToCamera(this.raw, camera instanceof Entity ? camera.raw : camera);
  }

  orientToCamera(camera: Camera3D | Readonly<Camera3DRaw>): boolean {
    return orientBillboardToCamera(this.raw, camera instanceof Entity ? camera.raw : camera);
  }
}
