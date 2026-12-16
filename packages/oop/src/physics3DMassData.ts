import type { Physics3DMassData as Physics3DMassDataRaw } from '@flighthq/physics3d/contract';
import { combinePhysics3DMassData, createPhysics3DMassData } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DMassData extends Entity {
  declare readonly raw: Physics3DMassDataRaw;

  constructor(raw: Physics3DMassDataRaw = createPhysics3DMassData()) {
    super(raw);
  }

  static create(): Physics3DMassData {
    return new Physics3DMassData(createPhysics3DMassData());
  }

  static override from(raw: Physics3DMassDataRaw): Physics3DMassData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DMassData(raw);
    if (wrapper instanceof Physics3DMassData) return wrapper;
    throw new TypeError('Cannot create Physics3DMassData: the entity already has a different wrapper');
  }

  get centerX(): number {
    return this.raw.centerX;
  }

  set centerX(value: number) {
    this.raw.centerX = value;
  }

  get centerY(): number {
    return this.raw.centerY;
  }

  set centerY(value: number) {
    this.raw.centerY = value;
  }

  get centerZ(): number {
    return this.raw.centerZ;
  }

  set centerZ(value: number) {
    this.raw.centerZ = value;
  }

  get inertiaXX(): number {
    return this.raw.inertiaXX;
  }

  set inertiaXX(value: number) {
    this.raw.inertiaXX = value;
  }

  get inertiaXY(): number {
    return this.raw.inertiaXY;
  }

  set inertiaXY(value: number) {
    this.raw.inertiaXY = value;
  }

  get inertiaXZ(): number {
    return this.raw.inertiaXZ;
  }

  set inertiaXZ(value: number) {
    this.raw.inertiaXZ = value;
  }

  get inertiaYY(): number {
    return this.raw.inertiaYY;
  }

  set inertiaYY(value: number) {
    this.raw.inertiaYY = value;
  }

  get inertiaYZ(): number {
    return this.raw.inertiaYZ;
  }

  set inertiaYZ(value: number) {
    this.raw.inertiaYZ = value;
  }

  get inertiaZZ(): number {
    return this.raw.inertiaZZ;
  }

  set inertiaZZ(value: number) {
    this.raw.inertiaZZ = value;
  }

  get mass(): number {
    return this.raw.mass;
  }

  set mass(value: number) {
    this.raw.mass = value;
  }

  combine(addend: Physics3DMassData | Readonly<Physics3DMassDataRaw>): void {
    combinePhysics3DMassData(this.raw, addend instanceof Entity ? addend.raw : addend);
  }
}
