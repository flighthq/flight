import type {
  Physics3DAbiExecutionResult as Physics3DAbiExecutionResultRaw,
  Physics3DAbiExecutionStatus,
} from '@flighthq/physics3d-abi/contract';
import { createPhysics3DAbiExecutionResult } from '@flighthq/physics3d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DAbiExecutionResult extends Entity {
  declare readonly raw: Physics3DAbiExecutionResultRaw;

  constructor(raw: Physics3DAbiExecutionResultRaw = createPhysics3DAbiExecutionResult()) {
    super(raw);
  }

  static create(): Physics3DAbiExecutionResult {
    return new Physics3DAbiExecutionResult(createPhysics3DAbiExecutionResult());
  }

  static override from(raw: Physics3DAbiExecutionResultRaw): Physics3DAbiExecutionResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiExecutionResult(raw);
    if (wrapper instanceof Physics3DAbiExecutionResult) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiExecutionResult: the entity already has a different wrapper');
  }

  get byteOffset(): number {
    return this.raw.byteOffset;
  }

  set byteOffset(value: number) {
    this.raw.byteOffset = value;
  }

  get commandIndex(): number {
    return this.raw.commandIndex;
  }

  set commandIndex(value: number) {
    this.raw.commandIndex = value;
  }

  get commandKind(): number {
    return this.raw.commandKind;
  }

  set commandKind(value: number) {
    this.raw.commandKind = value;
  }

  get status(): Physics3DAbiExecutionStatus {
    return this.raw.status;
  }

  set status(value: Physics3DAbiExecutionStatus) {
    this.raw.status = value;
  }
}
