import type {
  Physics3DAbiCommandBuffer as Physics3DAbiCommandBufferRaw,
  Physics3DAbiObjectId,
} from '@flighthq/physics3d-abi/contract';
import {
  clearPhysics3DAbiCommandBuffer,
  createPhysics3DAbiCommandBuffer,
  getPhysics3DAbiCommandBufferRemainingByteLength,
  writePhysics3DAbiApplyForceAtPointCommand,
  writePhysics3DAbiApplyForceCommand,
  writePhysics3DAbiApplyLinearImpulseAtPointCommand,
  writePhysics3DAbiApplyLinearImpulseCommand,
  writePhysics3DAbiApplyTorqueCommand,
  writePhysics3DAbiDestroyBodyCommand,
  writePhysics3DAbiDestroyColliderCommand,
  writePhysics3DAbiDestroyJointCommand,
  writePhysics3DAbiSetBodyCommand,
  writePhysics3DAbiSetColliderCommand,
  writePhysics3DAbiSetGravityCommand,
  writePhysics3DAbiSetJointCommand,
  writePhysics3DAbiSetSolverConfigCommand,
  writePhysics3DAbiWakeBodyCommand,
} from '@flighthq/physics3d-abi/contract';
import type {
  Physics3DCollider as Physics3DColliderRaw,
  Physics3DJoint as Physics3DJointRaw,
  Physics3DSolverConfig as Physics3DSolverConfigRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DCollider } from './physics3DCollider.ts';
import type { Physics3DJoint } from './physics3DJoint.ts';
import type { Physics3DSolverConfig } from './physics3DSolverConfig.ts';
import type { RigidBody3D } from './rigidBody3D.ts';

export class Physics3DAbiCommandBuffer extends Entity {
  declare readonly raw: Physics3DAbiCommandBufferRaw;

  constructor(raw: Physics3DAbiCommandBufferRaw = createPhysics3DAbiCommandBuffer()) {
    super(raw);
  }

  static create(byteCapacity?: number): Physics3DAbiCommandBuffer {
    return new Physics3DAbiCommandBuffer(createPhysics3DAbiCommandBuffer(byteCapacity));
  }

  static override from(raw: Physics3DAbiCommandBufferRaw): Physics3DAbiCommandBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiCommandBuffer(raw);
    if (wrapper instanceof Physics3DAbiCommandBuffer) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiCommandBuffer: the entity already has a different wrapper');
  }

  get buffer(): Physics3DAbiCommandBufferRaw['data']['buffer'] {
    return this.raw.data.buffer;
  }

  get byteLength(): number {
    return this.raw.byteLength;
  }

  set byteLength(value: number) {
    this.raw.byteLength = value;
  }

  get byteOffset(): number {
    return this.raw.data.byteOffset;
  }

  get BYTES_PER_ELEMENT(): number {
    return this.raw.data.BYTES_PER_ELEMENT;
  }

  get commandCount(): number {
    return this.raw.commandCount;
  }

  set commandCount(value: number) {
    this.raw.commandCount = value;
  }

  get data(): Uint8Array<ArrayBufferLike> {
    return this.raw.data;
  }

  get length(): number {
    return this.raw.data.length;
  }

  get remainingByteLength(): number {
    return getPhysics3DAbiCommandBufferRemainingByteLength(this.raw);
  }

  clear(): this {
    clearPhysics3DAbiCommandBuffer(this.raw);
    return this;
  }

  writeApplyForceAtPointCommand(
    bodyId: Physics3DAbiObjectId,
    x: number,
    y: number,
    z: number,
    pointX: number,
    pointY: number,
    pointZ: number,
  ): boolean {
    return writePhysics3DAbiApplyForceAtPointCommand(this.raw, bodyId, x, y, z, pointX, pointY, pointZ);
  }

  writeApplyForceCommand(bodyId: Physics3DAbiObjectId, x: number, y: number, z: number): boolean {
    return writePhysics3DAbiApplyForceCommand(this.raw, bodyId, x, y, z);
  }

  writeApplyLinearImpulseAtPointCommand(
    bodyId: Physics3DAbiObjectId,
    x: number,
    y: number,
    z: number,
    pointX: number,
    pointY: number,
    pointZ: number,
  ): boolean {
    return writePhysics3DAbiApplyLinearImpulseAtPointCommand(this.raw, bodyId, x, y, z, pointX, pointY, pointZ);
  }

  writeApplyLinearImpulseCommand(bodyId: Physics3DAbiObjectId, x: number, y: number, z: number): boolean {
    return writePhysics3DAbiApplyLinearImpulseCommand(this.raw, bodyId, x, y, z);
  }

  writeApplyTorqueCommand(bodyId: Physics3DAbiObjectId, x: number, y: number, z: number): boolean {
    return writePhysics3DAbiApplyTorqueCommand(this.raw, bodyId, x, y, z);
  }

  writeDestroyBodyCommand(bodyId: Physics3DAbiObjectId): boolean {
    return writePhysics3DAbiDestroyBodyCommand(this.raw, bodyId);
  }

  writeDestroyColliderCommand(colliderId: Physics3DAbiObjectId): boolean {
    return writePhysics3DAbiDestroyColliderCommand(this.raw, colliderId);
  }

  writeDestroyJointCommand(jointId: Physics3DAbiObjectId): boolean {
    return writePhysics3DAbiDestroyJointCommand(this.raw, jointId);
  }

  writeSetBodyCommand(bodyId: Physics3DAbiObjectId, body: RigidBody3D | Readonly<RigidBody3DRaw>): boolean {
    return writePhysics3DAbiSetBodyCommand(this.raw, bodyId, body instanceof Entity ? body.raw : body);
  }

  writeSetColliderCommand(
    colliderId: Physics3DAbiObjectId,
    bodyId: Physics3DAbiObjectId,
    collider: Physics3DCollider | Readonly<Physics3DColliderRaw>,
  ): boolean {
    return writePhysics3DAbiSetColliderCommand(
      this.raw,
      colliderId,
      bodyId,
      collider instanceof Entity ? collider.raw : collider,
    );
  }

  writeSetGravityCommand(x: number, y: number, z: number): boolean {
    return writePhysics3DAbiSetGravityCommand(this.raw, x, y, z);
  }

  writeSetJointCommand(jointId: Physics3DAbiObjectId, joint: Physics3DJoint | Readonly<Physics3DJointRaw>): boolean {
    return writePhysics3DAbiSetJointCommand(this.raw, jointId, joint instanceof Entity ? joint.raw : joint);
  }

  writeSetSolverConfigCommand(config: Physics3DSolverConfig | Readonly<Physics3DSolverConfigRaw>): boolean {
    return writePhysics3DAbiSetSolverConfigCommand(this.raw, config instanceof Entity ? config.raw : config);
  }

  writeWakeBodyCommand(bodyId: Physics3DAbiObjectId): boolean {
    return writePhysics3DAbiWakeBodyCommand(this.raw, bodyId);
  }
}
