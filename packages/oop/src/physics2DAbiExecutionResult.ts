import type {
  Physics2DAbiExecutionResult as Physics2DAbiExecutionResultRaw,
  Physics2DAbiExecutionStatus,
} from '@flighthq/physics2d-abi/contract';
import { createPhysics2DAbiExecutionResult } from '@flighthq/physics2d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DAbiExecutionResult extends Entity {
  declare readonly raw: Physics2DAbiExecutionResultRaw;

  constructor(raw: Physics2DAbiExecutionResultRaw = createPhysics2DAbiExecutionResult()) {
    super(raw);
  }

  static create(): Physics2DAbiExecutionResult {
    return new Physics2DAbiExecutionResult(createPhysics2DAbiExecutionResult());
  }

  static override from(raw: Physics2DAbiExecutionResultRaw): Physics2DAbiExecutionResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiExecutionResult(raw);
    if (wrapper instanceof Physics2DAbiExecutionResult) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiExecutionResult: the entity already has a different wrapper');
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

  get status(): Physics2DAbiExecutionStatus {
    return this.raw.status;
  }

  set status(value: Physics2DAbiExecutionStatus) {
    this.raw.status = value;
  }
}
