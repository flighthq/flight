import type {
  Physics3DBodyType,
  Physics3DCollider as Physics3DColliderRaw,
  Physics3DMassData as Physics3DMassDataRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';
import {
  clearRigidBody3DForces,
  createRigidBody3D,
  integrateRigidBody3DPose,
  integrateRigidBody3DVelocity,
  isRigidBody3DPairAwake,
  refreshRigidBody3DWorldInertia,
  setRigidBody3DMassData,
  updateRigidBody3DMassData,
  writeRigidBody3DWorldCenter,
} from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DMassData } from './physics3DMassData.ts';

export class RigidBody3D extends Entity {
  declare readonly raw: RigidBody3DRaw;

  constructor(raw: RigidBody3DRaw = createRigidBody3D()) {
    super(raw);
  }

  static create(type?: Physics3DBodyType): RigidBody3D {
    return new RigidBody3D(createRigidBody3D(type));
  }

  static override from(raw: RigidBody3DRaw): RigidBody3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RigidBody3D(raw);
    if (wrapper instanceof RigidBody3D) return wrapper;
    throw new TypeError('Cannot create RigidBody3D: the entity already has a different wrapper');
  }

  get angularDamping(): number {
    return this.raw.angularDamping;
  }

  set angularDamping(value: number) {
    this.raw.angularDamping = value;
  }

  get angularVelocityX(): number {
    return this.raw.angularVelocityX;
  }

  set angularVelocityX(value: number) {
    this.raw.angularVelocityX = value;
  }

  get angularVelocityY(): number {
    return this.raw.angularVelocityY;
  }

  set angularVelocityY(value: number) {
    this.raw.angularVelocityY = value;
  }

  get angularVelocityZ(): number {
    return this.raw.angularVelocityZ;
  }

  set angularVelocityZ(value: number) {
    this.raw.angularVelocityZ = value;
  }

  get bullet(): boolean {
    return this.raw.bullet;
  }

  set bullet(value: boolean) {
    this.raw.bullet = value;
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

  get colliders(): Physics3DColliderRaw[] {
    return this.raw.colliders;
  }

  set colliders(value: Physics3DColliderRaw[]) {
    this.raw.colliders = value;
  }

  get fixedRotation(): boolean {
    return this.raw.fixedRotation;
  }

  set fixedRotation(value: boolean) {
    this.raw.fixedRotation = value;
  }

  get forceX(): number {
    return this.raw.forceX;
  }

  set forceX(value: number) {
    this.raw.forceX = value;
  }

  get forceY(): number {
    return this.raw.forceY;
  }

  set forceY(value: number) {
    this.raw.forceY = value;
  }

  get forceZ(): number {
    return this.raw.forceZ;
  }

  set forceZ(value: number) {
    this.raw.forceZ = value;
  }

  get gravityScale(): number {
    return this.raw.gravityScale;
  }

  set gravityScale(value: number) {
    this.raw.gravityScale = value;
  }

  get index(): number {
    return this.raw.index;
  }

  set index(value: number) {
    this.raw.index = value;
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

  get inverseInertiaWorldXX(): number {
    return this.raw.inverseInertiaWorldXX;
  }

  set inverseInertiaWorldXX(value: number) {
    this.raw.inverseInertiaWorldXX = value;
  }

  get inverseInertiaWorldXY(): number {
    return this.raw.inverseInertiaWorldXY;
  }

  set inverseInertiaWorldXY(value: number) {
    this.raw.inverseInertiaWorldXY = value;
  }

  get inverseInertiaWorldXZ(): number {
    return this.raw.inverseInertiaWorldXZ;
  }

  set inverseInertiaWorldXZ(value: number) {
    this.raw.inverseInertiaWorldXZ = value;
  }

  get inverseInertiaWorldYY(): number {
    return this.raw.inverseInertiaWorldYY;
  }

  set inverseInertiaWorldYY(value: number) {
    this.raw.inverseInertiaWorldYY = value;
  }

  get inverseInertiaWorldYZ(): number {
    return this.raw.inverseInertiaWorldYZ;
  }

  set inverseInertiaWorldYZ(value: number) {
    this.raw.inverseInertiaWorldYZ = value;
  }

  get inverseInertiaWorldZZ(): number {
    return this.raw.inverseInertiaWorldZZ;
  }

  set inverseInertiaWorldZZ(value: number) {
    this.raw.inverseInertiaWorldZZ = value;
  }

  get inverseInertiaXX(): number {
    return this.raw.inverseInertiaXX;
  }

  set inverseInertiaXX(value: number) {
    this.raw.inverseInertiaXX = value;
  }

  get inverseInertiaXY(): number {
    return this.raw.inverseInertiaXY;
  }

  set inverseInertiaXY(value: number) {
    this.raw.inverseInertiaXY = value;
  }

  get inverseInertiaXZ(): number {
    return this.raw.inverseInertiaXZ;
  }

  set inverseInertiaXZ(value: number) {
    this.raw.inverseInertiaXZ = value;
  }

  get inverseInertiaYY(): number {
    return this.raw.inverseInertiaYY;
  }

  set inverseInertiaYY(value: number) {
    this.raw.inverseInertiaYY = value;
  }

  get inverseInertiaYZ(): number {
    return this.raw.inverseInertiaYZ;
  }

  set inverseInertiaYZ(value: number) {
    this.raw.inverseInertiaYZ = value;
  }

  get inverseInertiaZZ(): number {
    return this.raw.inverseInertiaZZ;
  }

  set inverseInertiaZZ(value: number) {
    this.raw.inverseInertiaZZ = value;
  }

  get inverseMass(): number {
    return this.raw.inverseMass;
  }

  set inverseMass(value: number) {
    this.raw.inverseMass = value;
  }

  get linearDamping(): number {
    return this.raw.linearDamping;
  }

  set linearDamping(value: number) {
    this.raw.linearDamping = value;
  }

  get mass(): number {
    return this.raw.mass;
  }

  set mass(value: number) {
    this.raw.mass = value;
  }

  get orientationW(): number {
    return this.raw.orientationW;
  }

  set orientationW(value: number) {
    this.raw.orientationW = value;
  }

  get orientationX(): number {
    return this.raw.orientationX;
  }

  set orientationX(value: number) {
    this.raw.orientationX = value;
  }

  get orientationY(): number {
    return this.raw.orientationY;
  }

  set orientationY(value: number) {
    this.raw.orientationY = value;
  }

  get orientationZ(): number {
    return this.raw.orientationZ;
  }

  set orientationZ(value: number) {
    this.raw.orientationZ = value;
  }

  get sleepEnabled(): boolean {
    return this.raw.sleepEnabled;
  }

  set sleepEnabled(value: boolean) {
    this.raw.sleepEnabled = value;
  }

  get sleeping(): boolean {
    return this.raw.sleeping;
  }

  set sleeping(value: boolean) {
    this.raw.sleeping = value;
  }

  get sleepTimer(): number {
    return this.raw.sleepTimer;
  }

  set sleepTimer(value: number) {
    this.raw.sleepTimer = value;
  }

  get torqueX(): number {
    return this.raw.torqueX;
  }

  set torqueX(value: number) {
    this.raw.torqueX = value;
  }

  get torqueY(): number {
    return this.raw.torqueY;
  }

  set torqueY(value: number) {
    this.raw.torqueY = value;
  }

  get torqueZ(): number {
    return this.raw.torqueZ;
  }

  set torqueZ(value: number) {
    this.raw.torqueZ = value;
  }

  get type(): Physics3DBodyType {
    return this.raw.type;
  }

  set type(value: Physics3DBodyType) {
    this.raw.type = value;
  }

  get velocityX(): number {
    return this.raw.velocityX;
  }

  set velocityX(value: number) {
    this.raw.velocityX = value;
  }

  get velocityY(): number {
    return this.raw.velocityY;
  }

  set velocityY(value: number) {
    this.raw.velocityY = value;
  }

  get velocityZ(): number {
    return this.raw.velocityZ;
  }

  set velocityZ(value: number) {
    this.raw.velocityZ = value;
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

  clearForces(): void {
    clearRigidBody3DForces(this.raw);
  }

  integratePose(dt: number): void {
    integrateRigidBody3DPose(this.raw, dt);
  }

  integrateVelocity(gravityX: number, gravityY: number, gravityZ: number, dt: number): void {
    integrateRigidBody3DVelocity(this.raw, gravityX, gravityY, gravityZ, dt);
  }

  isPairAwake(b: RigidBody3D | Readonly<RigidBody3DRaw>): boolean {
    return isRigidBody3DPairAwake(this.raw, b instanceof Entity ? b.raw : b);
  }

  refreshWorldInertia(): void {
    refreshRigidBody3DWorldInertia(this.raw);
  }

  setMassData(data: Physics3DMassData | Readonly<Physics3DMassDataRaw>): void {
    setRigidBody3DMassData(this.raw, data instanceof Entity ? data.raw : data);
  }

  updateMassData(): void {
    updateRigidBody3DMassData(this.raw);
  }

  writeWorldCenter(out: number[]): void {
    writeRigidBody3DWorldCenter(this.raw, out);
  }
}
