import type { RandomSource as RandomSourceRaw } from '@flighthq/math/contract';
import type { ParticleEmitterState as ParticleEmitterStateRaw } from '@flighthq/particles/contract';
import { createParticleEmitterState } from '@flighthq/particles/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { RandomSource } from './randomSource.ts';

export class ParticleEmitterState extends Entity {
  declare readonly raw: ParticleEmitterStateRaw;

  constructor(raw: ParticleEmitterStateRaw = createParticleEmitterState()) {
    super(raw);
  }

  static create(random?: RandomSource | RandomSourceRaw): ParticleEmitterState {
    return new ParticleEmitterState(createParticleEmitterState(random instanceof Entity ? random.raw : random));
  }

  static override from(raw: ParticleEmitterStateRaw): ParticleEmitterState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ParticleEmitterState(raw);
    if (wrapper instanceof ParticleEmitterState) return wrapper;
    throw new TypeError('Cannot create ParticleEmitterState: the entity already has a different wrapper');
  }

  get burstTimer(): number {
    return this.raw.burstTimer;
  }

  set burstTimer(value: number) {
    this.raw.burstTimer = value;
  }

  get colorBirth(): Float32Array {
    return this.raw.colorBirth;
  }

  set colorBirth(value: Float32Array) {
    this.raw.colorBirth = value;
  }

  get colorDeath(): Float32Array {
    return this.raw.colorDeath;
  }

  set colorDeath(value: Float32Array) {
    this.raw.colorDeath = value;
  }

  get emitterAge(): number {
    return this.raw.emitterAge;
  }

  set emitterAge(value: number) {
    this.raw.emitterAge = value;
  }

  get lifetimes(): Float32Array {
    return this.raw.lifetimes;
  }

  set lifetimes(value: Float32Array) {
    this.raw.lifetimes = value;
  }

  get prevX(): number {
    return this.raw.prevX;
  }

  set prevX(value: number) {
    this.raw.prevX = value;
  }

  get prevY(): number {
    return this.raw.prevY;
  }

  set prevY(value: number) {
    this.raw.prevY = value;
  }

  get prevZ(): number {
    return this.raw.prevZ;
  }

  set prevZ(value: number) {
    this.raw.prevZ = value;
  }

  get random(): RandomSource {
    const raw = this.raw.random;
    return RandomSource.from(raw);
  }

  set random(value: RandomSource | RandomSourceRaw) {
    this.raw.random = value instanceof Entity ? value.raw : value;
  }

  get rotationSpeeds(): Float32Array {
    return this.raw.rotationSpeeds;
  }

  set rotationSpeeds(value: Float32Array) {
    this.raw.rotationSpeeds = value;
  }

  get scales(): Float32Array {
    return this.raw.scales;
  }

  set scales(value: Float32Array) {
    this.raw.scales = value;
  }

  get spawnAccumulator(): number {
    return this.raw.spawnAccumulator;
  }

  set spawnAccumulator(value: number) {
    this.raw.spawnAccumulator = value;
  }

  get velocities(): Float32Array {
    return this.raw.velocities;
  }

  set velocities(value: Float32Array) {
    this.raw.velocities = value;
  }
}
