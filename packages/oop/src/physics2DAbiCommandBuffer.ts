import type {
  Physics2DAbiCommandBuffer as Physics2DAbiCommandBufferRaw,
  Physics2DAbiObjectId,
} from '@flighthq/physics2d-abi/contract';
import {
  clearPhysics2DAbiCommandBuffer,
  createPhysics2DAbiCommandBuffer,
  getPhysics2DAbiCommandBufferRemainingByteLength,
  writePhysics2DAbiApplyForceAtPointCommand,
  writePhysics2DAbiApplyForceCommand,
  writePhysics2DAbiApplyLinearImpulseAtPointCommand,
  writePhysics2DAbiApplyLinearImpulseCommand,
  writePhysics2DAbiApplyTorqueCommand,
  writePhysics2DAbiDestroyBodyCommand,
  writePhysics2DAbiDestroyColliderCommand,
  writePhysics2DAbiDestroyJointCommand,
  writePhysics2DAbiSetBodyCommand,
  writePhysics2DAbiSetColliderCommand,
  writePhysics2DAbiSetGravityCommand,
  writePhysics2DAbiSetJointCommand,
  writePhysics2DAbiSetSolverConfigCommand,
  writePhysics2DAbiWakeBodyCommand,
} from '@flighthq/physics2d-abi/contract';
import type {
  Physics2DCollider as Physics2DColliderRaw,
  Physics2DJoint as Physics2DJointRaw,
  Physics2DSolverConfig as Physics2DSolverConfigRaw,
  RigidBody2D as RigidBody2DRaw,
} from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DCollider } from './physics2DCollider.ts';
import type { Physics2DJoint } from './physics2DJoint.ts';
import type { Physics2DSolverConfig } from './physics2DSolverConfig.ts';
import type { RigidBody2D } from './rigidBody2D.ts';

export class Physics2DAbiCommandBuffer extends Entity {
  declare readonly raw: Physics2DAbiCommandBufferRaw;

  constructor(raw: Physics2DAbiCommandBufferRaw = createPhysics2DAbiCommandBuffer()) {
    super(raw);
  }

  static create(byteCapacity?: number): Physics2DAbiCommandBuffer {
    return new Physics2DAbiCommandBuffer(createPhysics2DAbiCommandBuffer(byteCapacity));
  }

  static override from(raw: Physics2DAbiCommandBufferRaw): Physics2DAbiCommandBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiCommandBuffer(raw);
    if (wrapper instanceof Physics2DAbiCommandBuffer) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiCommandBuffer: the entity already has a different wrapper');
  }

  get buffer(): Physics2DAbiCommandBufferRaw['data']['buffer'] {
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
    return getPhysics2DAbiCommandBufferRemainingByteLength(this.raw);
  }

  clear(): this {
    clearPhysics2DAbiCommandBuffer(this.raw);
    return this;
  }

  writeApplyForceAtPointCommand(
    bodyId: Physics2DAbiObjectId,
    x: number,
    y: number,
    pointX: number,
    pointY: number,
  ): boolean {
    return writePhysics2DAbiApplyForceAtPointCommand(this.raw, bodyId, x, y, pointX, pointY);
  }

  writeApplyForceCommand(bodyId: Physics2DAbiObjectId, x: number, y: number): boolean {
    return writePhysics2DAbiApplyForceCommand(this.raw, bodyId, x, y);
  }

  writeApplyLinearImpulseAtPointCommand(
    bodyId: Physics2DAbiObjectId,
    x: number,
    y: number,
    pointX: number,
    pointY: number,
  ): boolean {
    return writePhysics2DAbiApplyLinearImpulseAtPointCommand(this.raw, bodyId, x, y, pointX, pointY);
  }

  writeApplyLinearImpulseCommand(bodyId: Physics2DAbiObjectId, x: number, y: number): boolean {
    return writePhysics2DAbiApplyLinearImpulseCommand(this.raw, bodyId, x, y);
  }

  writeApplyTorqueCommand(bodyId: Physics2DAbiObjectId, torque: number): boolean {
    return writePhysics2DAbiApplyTorqueCommand(this.raw, bodyId, torque);
  }

  writeDestroyBodyCommand(bodyId: Physics2DAbiObjectId): boolean {
    return writePhysics2DAbiDestroyBodyCommand(this.raw, bodyId);
  }

  writeDestroyColliderCommand(colliderId: Physics2DAbiObjectId): boolean {
    return writePhysics2DAbiDestroyColliderCommand(this.raw, colliderId);
  }

  writeDestroyJointCommand(jointId: Physics2DAbiObjectId): boolean {
    return writePhysics2DAbiDestroyJointCommand(this.raw, jointId);
  }

  writeSetBodyCommand(bodyId: Physics2DAbiObjectId, body: RigidBody2D | Readonly<RigidBody2DRaw>): boolean {
    return writePhysics2DAbiSetBodyCommand(this.raw, bodyId, body instanceof Entity ? body.raw : body);
  }

  writeSetColliderCommand(
    colliderId: Physics2DAbiObjectId,
    bodyId: Physics2DAbiObjectId,
    collider: Physics2DCollider | Readonly<Physics2DColliderRaw>,
  ): boolean {
    return writePhysics2DAbiSetColliderCommand(
      this.raw,
      colliderId,
      bodyId,
      collider instanceof Entity ? collider.raw : collider,
    );
  }

  writeSetGravityCommand(x: number, y: number): boolean {
    return writePhysics2DAbiSetGravityCommand(this.raw, x, y);
  }

  writeSetJointCommand(
    jointId: Physics2DAbiObjectId,
    bodyAId: Physics2DAbiObjectId,
    bodyBId: Physics2DAbiObjectId,
    joint: Physics2DJoint | Readonly<Physics2DJointRaw>,
  ): boolean {
    return writePhysics2DAbiSetJointCommand(
      this.raw,
      jointId,
      bodyAId,
      bodyBId,
      joint instanceof Entity ? joint.raw : joint,
    );
  }

  writeSetSolverConfigCommand(config: Physics2DSolverConfig | Readonly<Physics2DSolverConfigRaw>): boolean {
    return writePhysics2DAbiSetSolverConfigCommand(this.raw, config instanceof Entity ? config.raw : config);
  }

  writeWakeBodyCommand(bodyId: Physics2DAbiObjectId): boolean {
    return writePhysics2DAbiWakeBodyCommand(this.raw, bodyId);
  }
}
