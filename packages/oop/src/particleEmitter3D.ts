import type { AabbLike, Matrix4Like, Vector3Like } from '@flighthq/geometry/contract';
import type {
  ParticleEmitter3D as ParticleEmitter3DRaw,
  ParticleEmitterCallbacks,
  ParticleEmitterData,
} from '@flighthq/particleemitter/contract';
import {
  ParticleEmitter3DKind,
  appendParticleEmitter3DParticle,
  clearParticleEmitter3D,
  cloneParticleEmitter3D,
  compactParticleEmitter3D,
  computeParticleEmitter3DLocalBoundsAabb,
  createParticleEmitter3D,
  emitParticleBurst3D,
  getParticleEmitter3DCapacity,
  getParticleEmitter3DParticleAlpha,
  getParticleEmitter3DParticleId,
  getParticleEmitter3DParticleVelocity,
  isParticleEmitter3DComplete,
  prewarmParticleEmitter3D,
  removeParticleEmitter3DParticle,
  reserveParticleEmitter3D,
  setParticleEmitter3DParticle,
  setParticleEmitter3DParticleAlpha,
  setParticleEmitter3DParticleColor,
  setParticleEmitter3DParticleVelocity,
  sortParticleEmitter3DIndicesByViewDepth,
  stepParticleEmitter3D,
  updateParticleEmitter3D,
} from '@flighthq/particleemitter/contract';
import type {
  ParticleBlendMode,
  ParticleCollider,
  ParticleEmitterConfig as ParticleEmitterConfigRaw,
  ParticleEmitterState as ParticleEmitterStateRaw,
  ParticleForce,
} from '@flighthq/particles/contract';
import type { TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';

import type { Aabb } from './aabb.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Matrix4 } from './matrix4.ts';
import { Node3D } from './node3D.ts';
import type { ParticleEmitterConfig } from './particleEmitterConfig.ts';
import type { ParticleEmitterState } from './particleEmitterState.ts';
import { TextureAtlas } from './textureAtlas.ts';
import type { Vector3 } from './vector3.ts';

export class ParticleEmitter3D extends Node3D {
  static {
    registerEntityClass(ParticleEmitter3DKind, ParticleEmitter3D);
  }

  declare readonly raw: ParticleEmitter3DRaw;

  constructor(raw: ParticleEmitter3DRaw = createParticleEmitter3D()) {
    super(raw);
  }

  static override create(): ParticleEmitter3D {
    return new ParticleEmitter3D(createParticleEmitter3D());
  }

  static override from(raw: ParticleEmitter3DRaw): ParticleEmitter3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ParticleEmitter3D
        ? (new Class(raw) as ParticleEmitter3D)
        : new ParticleEmitter3D(raw);
    }
    if (wrapper instanceof ParticleEmitter3D) return wrapper;
    throw new TypeError('Cannot create ParticleEmitter3D: the entity already has a different wrapper');
  }

  get alphas(): Float32Array {
    return this.raw.data.alphas;
  }

  set alphas(value: Float32Array) {
    this.raw.data.alphas = value;
  }

  get atlas(): TextureAtlas | null {
    const raw = this.raw.data.atlas;
    return raw === null || raw === undefined ? raw : TextureAtlas.from(raw);
  }

  set atlas(value: TextureAtlas | TextureAtlasRaw | null) {
    this.raw.data.atlas = value instanceof Entity ? value.raw : value;
  }

  get blendMode(): ParticleBlendMode {
    return this.raw.blendMode;
  }

  set blendMode(value: ParticleBlendMode) {
    this.raw.blendMode = value;
  }

  get capacity(): number {
    return getParticleEmitter3DCapacity(this.raw);
  }

  get colors(): Float32Array {
    return this.raw.data.colors;
  }

  set colors(value: Float32Array) {
    this.raw.data.colors = value;
  }

  override get data(): ParticleEmitterData {
    return this.raw.data;
  }

  override set data(value: ParticleEmitterData) {
    this.raw.data = value;
  }

  get ids(): Uint16Array {
    return this.raw.data.ids;
  }

  set ids(value: Uint16Array) {
    this.raw.data.ids = value;
  }

  get particleCount(): number {
    return this.raw.data.particleCount;
  }

  set particleCount(value: number) {
    this.raw.data.particleCount = value;
  }

  get positionsZ(): Float32Array {
    return this.raw.data.positionsZ;
  }

  set positionsZ(value: Float32Array) {
    this.raw.data.positionsZ = value;
  }

  get transforms(): Float32Array {
    return this.raw.data.transforms;
  }

  set transforms(value: Float32Array) {
    this.raw.data.transforms = value;
  }

  get velocities(): Float32Array {
    return this.raw.data.velocities;
  }

  set velocities(value: Float32Array) {
    this.raw.data.velocities = value;
  }

  get worldSpace(): boolean {
    return this.raw.data.worldSpace;
  }

  set worldSpace(value: boolean) {
    this.raw.data.worldSpace = value;
  }

  appendParticle(id: number, x: number, y: number, z: number, rotation: number, scale: number): number {
    return appendParticleEmitter3DParticle(this.raw, id, x, y, z, rotation, scale);
  }

  clear(): void {
    clearParticleEmitter3D(this.raw);
  }

  clone(): ParticleEmitter3D {
    return ParticleEmitter3D.from(cloneParticleEmitter3D(this.raw));
  }

  compact(): void {
    compactParticleEmitter3D(this.raw);
  }

  computeLocalBoundsAabb(out: Aabb | AabbLike): void {
    computeParticleEmitter3DLocalBoundsAabb(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Emits `count` particles at once at (`x`, `y`, `z`), the 3D counterpart of `emitParticleBurst2D`.
   * Returns the number spawned. `tint` (packed 0xRRGGBBAA, optional; build one with `packColor` or `packOpaqueColor` from `@flighthq/color`) multiplies
   * each particle's config-derived spawn color and alpha.
   */
  emitBurst3D(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    count: number,
    x: number,
    y: number,
    z: number,
    tint?: number,
  ): number {
    return emitParticleBurst3D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      count,
      x,
      y,
      z,
      tint,
    );
  }

  getParticleAlpha(index: number): number {
    return getParticleEmitter3DParticleAlpha(this.raw, index);
  }

  getParticleId(index: number): number {
    return getParticleEmitter3DParticleId(this.raw, index);
  }

  getParticleVelocity(index: number, out: Vector3 | Vector3Like): boolean {
    return getParticleEmitter3DParticleVelocity(out instanceof Entity ? out.raw : out, this.raw, index);
  }

  isComplete(
    state: ParticleEmitterState | Readonly<ParticleEmitterStateRaw>,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
  ): boolean {
    return isParticleEmitter3DComplete(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
    );
  }

  prewarm(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    duration: number,
    stepDeltaTime?: number,
    callbacks?: ParticleEmitterCallbacks,
  ): void {
    prewarmParticleEmitter3D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      duration,
      stepDeltaTime,
      callbacks,
    );
  }

  removeParticle(index: number): void {
    removeParticleEmitter3DParticle(this.raw, index);
  }

  reserve(capacity: number): void {
    reserveParticleEmitter3D(this.raw, capacity);
  }

  setParticle(index: number, id: number, x: number, y: number, z: number, rotation: number, scale: number): void {
    setParticleEmitter3DParticle(this.raw, index, id, x, y, z, rotation, scale);
  }

  setParticleAlpha(index: number, alpha: number): void {
    setParticleEmitter3DParticleAlpha(this.raw, index, alpha);
  }

  setParticleColor(index: number, r: number, g: number, b: number): void {
    setParticleEmitter3DParticleColor(this.raw, index, r, g, b);
  }

  setParticleVelocity(index: number, vx: number, vy: number, vz: number): void {
    setParticleEmitter3DParticleVelocity(this.raw, index, vx, vy, vz);
  }

  sortIndicesByViewDepth(
    outIndices: Uint32Array,
    outViewDepths: Float64Array,
    positionToView: Matrix4 | Readonly<Matrix4Like>,
  ): boolean {
    return sortParticleEmitter3DIndicesByViewDepth(
      outIndices,
      outViewDepths,
      this.raw,
      positionToView instanceof Entity ? positionToView.raw : positionToView,
    );
  }

  step(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    deltaTime: number,
    forces?: ReadonlyArray<ParticleForce>,
    colliders?: ReadonlyArray<ParticleCollider>,
    callbacks?: ParticleEmitterCallbacks,
  ): void {
    stepParticleEmitter3D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      deltaTime,
      forces,
      colliders,
      callbacks,
    );
  }

  update(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    deltaTime: number,
    callbacks?: ParticleEmitterCallbacks,
  ): void {
    updateParticleEmitter3D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      deltaTime,
      callbacks,
    );
  }
}
