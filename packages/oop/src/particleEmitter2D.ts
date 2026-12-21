import type { Rectangle as RectangleRaw, Vector2Like } from '@flighthq/geometry/contract';
import type {
  ParticleEmitter2D as ParticleEmitter2DRaw,
  ParticleEmitterCallbacks,
  ParticleEmitterData,
} from '@flighthq/particleemitter/contract';
import {
  ParticleEmitter2DKind,
  appendParticleEmitter2DParticle,
  clearParticleEmitter2D,
  cloneParticleEmitter2D,
  compactParticleEmitter2D,
  computeParticleEmitter2DLocalBoundsRectangle,
  createParticleEmitter2D,
  emitParticleBurst2D,
  getParticleEmitter2DCapacity,
  getParticleEmitter2DParticleAlpha,
  getParticleEmitter2DParticleId,
  getParticleEmitter2DParticleVelocity,
  isParticleEmitter2DComplete,
  prewarmParticleEmitter2D,
  removeParticleEmitter2DParticle,
  reserveParticleEmitter2D,
  setParticleEmitter2DLocalBoundsRectangle,
  setParticleEmitter2DParticle,
  setParticleEmitter2DParticleAlpha,
  setParticleEmitter2DParticleColor,
  setParticleEmitter2DParticleVelocity,
  stepParticleEmitter2D,
  updateParticleEmitter2D,
} from '@flighthq/particleemitter/contract';
import type {
  ParticleCollider,
  ParticleEmitterConfig as ParticleEmitterConfigRaw,
  ParticleEmitterState as ParticleEmitterStateRaw,
  ParticleForce,
} from '@flighthq/particles/contract';
import type { TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { ParticleEmitterConfig } from './particleEmitterConfig.ts';
import type { ParticleEmitterState } from './particleEmitterState.ts';
import type { Rectangle } from './rectangle.ts';
import { TextureAtlas } from './textureAtlas.ts';
import type { Vector2 } from './vector2.ts';

export class ParticleEmitter2D extends Node2D {
  static {
    registerEntityClass(ParticleEmitter2DKind, ParticleEmitter2D);
  }

  declare readonly raw: ParticleEmitter2DRaw;

  constructor(raw: ParticleEmitter2DRaw = createParticleEmitter2D()) {
    super(raw);
  }

  static override create(): ParticleEmitter2D {
    return new ParticleEmitter2D(createParticleEmitter2D());
  }

  static override from(raw: ParticleEmitter2DRaw): ParticleEmitter2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ParticleEmitter2D
        ? (new Class(raw) as ParticleEmitter2D)
        : new ParticleEmitter2D(raw);
    }
    if (wrapper instanceof ParticleEmitter2D) return wrapper;
    throw new TypeError('Cannot create ParticleEmitter2D: the entity already has a different wrapper');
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

  get capacity(): number {
    return getParticleEmitter2DCapacity(this.raw);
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

  /**
   * Appends a new particle at the end of `target`, auto-growing capacity via `reserveParticleEmitter2D`.
   * Returns the new particle index. Color defaults to white (1, 1, 1) and alpha to 1.0 unless
   * overridden with `setParticleEmitter2DParticleColor` / `setParticleEmitter2DParticleAlpha`.
   */
  appendParticle(id: number, x: number, y: number, rotation: number, scale: number): number {
    return appendParticleEmitter2DParticle(this.raw, id, x, y, rotation, scale);
  }

  /** Sets `target.data.particleCount = 0`, keeping allocated capacity. */
  clear(): void {
    clearParticleEmitter2D(this.raw);
  }

  /**
   * Deep-copies `source` into a new `ParticleEmitter2D` with independent typed arrays and a fresh runtime.
   * The new emitter has the same `particleCount`, `atlas`, and `worldSpace` flag, but its
   * `transforms`, `alphas`, `colors`, `ids`, and `velocities` are cloned typed arrays.
   */
  clone(): ParticleEmitter2D {
    return ParticleEmitter2D.from(cloneParticleEmitter2D(this.raw));
  }

  /**
   * Compacts the particle buffer by removing entries whose id equals `0xffff` (the Uint16Array
   * sentinel for logically deleted slots). Preserves the relative order of remaining entries.
   * After compaction, `particleCount` equals the number of non-sentinel entries.
   *
   * Use after a series of swap-removes with manual id-zeroing when stable iteration order is needed.
   * For simple swap-remove workflows, compaction is not required.
   */
  compact(): void {
    compactParticleEmitter2D(this.raw);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeParticleEmitter2DLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  /** Emit `count` particles immediately at an arbitrary point (in the emitter's
   *  simulation space), independent of the emitter's own spawn rate, bursts, or
   *  duration. Returns the number actually spawned (capped by `maxParticles`).
   *
   *  This is the building block for sub-emitters: call it from an `onDeath` /
   *  `onSpawn` callback to spawn a child effect at the event position (explosions,
   *  debris, impact sparks), or once per live particle for trails. The child
   *  emitter/state/config are completely independent of the parent.
   *
   *  Spawn randomness is drawn from `state.random`, so a seeded child state keeps
   *  sub-emitter output deterministic.
   *
   *  `tint` (packed 0xRRGGBBAA, optional; build one with `packColor` or `packOpaqueColor` from `@flighthq/color`) modulates the config-derived spawn color
   *  and alpha per particle — the seam for per-particle source-pixel coloring
   *  (a white config × tint = tint). See {@link emitParticleBurst3D} for the tint
   *  interaction with color curves and variance. */
  emitBurst2D(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    count: number,
    x: number,
    y: number,
    tint?: number,
  ): number {
    return emitParticleBurst2D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      count,
      x,
      y,
      tint,
    );
  }

  /**
   * Returns the alpha of particle `index`, or -1 when `index` is out of range.
   * Bounds-checked against `particleCount`.
   */
  getParticleAlpha(index: number): number {
    return getParticleEmitter2DParticleAlpha(this.raw, index);
  }

  /**
   * Returns the region id of particle `index`, or -1 when `index` is out of range.
   * Bounds-checked against `particleCount`.
   */
  getParticleId(index: number): number {
    return getParticleEmitter2DParticleId(this.raw, index);
  }

  /**
   * Writes the velocity (vx, vy) of particle `index` into `out.x` and `out.y`.
   * Returns false and writes nothing when `index` is out of range.
   */
  getParticleVelocity(index: number, out: Vector2 | Vector2Like): boolean {
    return getParticleEmitter2DParticleVelocity(out instanceof Entity ? out.raw : out, this.raw, index);
  }

  /** True once a finite, non-looping emitter has finished emitting AND all of its
   *  particles have died — i.e. a one-shot effect that is safe to recycle/remove.
   *  Always false for infinite or looping emitters (they never finish). */
  isComplete(
    state: ParticleEmitterState | Readonly<ParticleEmitterStateRaw>,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
  ): boolean {
    return isParticleEmitter2DComplete(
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
    prewarmParticleEmitter2D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      duration,
      stepDeltaTime,
      callbacks,
    );
  }

  /**
   * Swap-removes particle `index` with the last particle (O(1)), decrementing `particleCount`.
   * Does not preserve order — the particle that was at `particleCount-1` moves to `index`.
   * No-ops when `index` is out of range.
   */
  removeParticle(index: number): void {
    removeParticleEmitter2DParticle(this.raw, index);
  }

  reserve(capacity: number): void {
    reserveParticleEmitter2D(this.raw, capacity);
  }

  setLocalBoundsRectangle(rect: Rectangle | Readonly<RectangleRaw>): void {
    setParticleEmitter2DLocalBoundsRectangle(this.raw, rect instanceof Entity ? rect.raw : rect);
  }

  /**
   * Sets the full transform and id for particle `index`.
   * No-ops when `index` is out of range (`[0, particleCount)`).
   */
  setParticle(index: number, id: number, x: number, y: number, rotation: number, scale: number): void {
    setParticleEmitter2DParticle(this.raw, index, id, x, y, rotation, scale);
  }

  /**
   * Sets the alpha of particle `index`. No-ops when `index` is out of range.
   */
  setParticleAlpha(index: number, alpha: number): void {
    setParticleEmitter2DParticleAlpha(this.raw, index, alpha);
  }

  /**
   * Sets the color (r, g, b, 0–1 normalized) of particle `index`. No-ops when `index` is out of range.
   */
  setParticleColor(index: number, r: number, g: number, b: number): void {
    setParticleEmitter2DParticleColor(this.raw, index, r, g, b);
  }

  /**
   * Sets the velocity (vx, vy) of particle `index`. No-ops when `index` is out of range.
   */
  setParticleVelocity(index: number, vx: number, vy: number): void {
    setParticleEmitter2DParticleVelocity(this.raw, index, vx, vy);
  }

  /**
   * Convenience wrapper for the SoA typed-array emitter that folds the canonical three-step update
   * sequence — `applyParticleForces` → `updateParticleEmitter2D` → `applyParticleCollisions` — into a
   * single call.
   *
   * The three primitives remain exported for advanced use (custom interleaving, per-force-group
   * timing, etc.). Use this function for the common case where all forces and colliders apply each
   * frame in the documented order.
   *
   * @param emitter - The SoA particle emitter node.
   * @param state - Mutable per-emitter simulation state.
   * @param config - Immutable emitter configuration.
   * @param deltaTime - Elapsed time in seconds since the last step.
   * @param forces - Optional force fields to apply before integration (e.g. wind, attractor).
   * @param colliders - Optional colliders to resolve after integration (e.g. plane, circle).
   * @param callbacks - Optional spawn/death callbacks.
   */
  step(
    state: ParticleEmitterState | ParticleEmitterStateRaw,
    config: ParticleEmitterConfig | Readonly<ParticleEmitterConfigRaw>,
    deltaTime: number,
    forces?: ReadonlyArray<ParticleForce>,
    colliders?: ReadonlyArray<ParticleCollider>,
    callbacks?: ParticleEmitterCallbacks,
  ): void {
    stepParticleEmitter2D(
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
    updateParticleEmitter2D(
      this.raw,
      state instanceof Entity ? state.raw : state,
      config instanceof Entity ? config.raw : config,
      deltaTime,
      callbacks,
    );
  }
}
