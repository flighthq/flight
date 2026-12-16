import type {
  ParticleBlendMode,
  ParticleConfigIssue,
  ParticleCurve,
  ParticleEmitterConfig as ParticleEmitterConfigRaw,
  ParticleEmitterShape,
} from '@flighthq/particles/contract';
import {
  createParticleEmitterConfig,
  getParticleEmitterConfigAlphaEnd,
  getParticleEmitterConfigAlphaStart,
  getParticleEmitterConfigBurstCount,
  getParticleEmitterConfigBurstInterval,
  getParticleEmitterConfigColorEndB,
  getParticleEmitterConfigColorEndG,
  getParticleEmitterConfigColorEndR,
  getParticleEmitterConfigColorEndVarianceB,
  getParticleEmitterConfigColorEndVarianceG,
  getParticleEmitterConfigColorEndVarianceR,
  getParticleEmitterConfigColorStartB,
  getParticleEmitterConfigColorStartG,
  getParticleEmitterConfigColorStartR,
  getParticleEmitterConfigColorStartVarianceB,
  getParticleEmitterConfigColorStartVarianceG,
  getParticleEmitterConfigColorStartVarianceR,
  getParticleEmitterConfigDirectionX,
  getParticleEmitterConfigDirectionY,
  getParticleEmitterConfigDirectionZ,
  getParticleEmitterConfigDuration,
  getParticleEmitterConfigEmitterConeAngle,
  getParticleEmitterConfigEmitterDepth,
  getParticleEmitterConfigEmitterHeight,
  getParticleEmitterConfigEmitterRadius,
  getParticleEmitterConfigEmitterShape,
  getParticleEmitterConfigEmitterWidth,
  getParticleEmitterConfigFrameCount,
  getParticleEmitterConfigFrameRate,
  getParticleEmitterConfigGravityX,
  getParticleEmitterConfigGravityY,
  getParticleEmitterConfigGravityZ,
  getParticleEmitterConfigLifetimeMax,
  getParticleEmitterConfigLifetimeMin,
  getParticleEmitterConfigLoop,
  getParticleEmitterConfigMaxParticles,
  getParticleEmitterConfigRegionIdMax,
  getParticleEmitterConfigRegionIdMin,
  getParticleEmitterConfigRotationSpeedMax,
  getParticleEmitterConfigRotationSpeedMin,
  getParticleEmitterConfigScaleEnd,
  getParticleEmitterConfigScaleMax,
  getParticleEmitterConfigScaleMin,
  getParticleEmitterConfigSpawnRate,
  getParticleEmitterConfigSpeedMax,
  getParticleEmitterConfigSpeedMin,
  getParticleEmitterConfigSpread,
  getParticleEmitterConfigVelocityInheritance,
  getParticleEmitterConfigWorldSpace,
  normalizeParticleEmitterConfig,
  validateParticleEmitterConfig,
} from '@flighthq/particles/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ParticleEmitterConfig extends Entity {
  declare readonly raw: ParticleEmitterConfigRaw;

  constructor(raw: ParticleEmitterConfigRaw = createParticleEmitterConfig()) {
    super(raw);
  }

  static create(config?: Partial<ParticleEmitterConfigRaw>): ParticleEmitterConfig {
    return new ParticleEmitterConfig(createParticleEmitterConfig(config));
  }

  static override from(raw: ParticleEmitterConfigRaw): ParticleEmitterConfig {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ParticleEmitterConfig(raw);
    if (wrapper instanceof ParticleEmitterConfig) return wrapper;
    throw new TypeError('Cannot create ParticleEmitterConfig: the entity already has a different wrapper');
  }

  /** Return a copy of the config with every value coerced to something the
   *  simulation can run safely: non-finite numbers fall back to their defaults,
   *  negative counts/rates/sizes are clamped to 0, integer fields are floored, and
   *  `frameCount` is forced to >= 1. Range inversions (e.g. lifetimeMin > max) are
   *  left intact since they simulate correctly — use {@link validateParticleEmitterConfig}
   *  to surface those to the author. Safe to call on partial input. */
  static normalize(config?: Partial<ParticleEmitterConfigRaw>): ParticleEmitterConfig {
    return ParticleEmitterConfig.from(normalizeParticleEmitterConfig(config));
  }

  get alphaCurve(): ParticleCurve | null {
    return this.raw.alphaCurve;
  }

  get alphaEnd(): number {
    return this.raw.alphaEnd;
  }

  get alphaStart(): number {
    return this.raw.alphaStart;
  }

  get blendMode(): ParticleBlendMode | null {
    return this.raw.blendMode;
  }

  get burstCount(): number {
    return this.raw.burstCount;
  }

  get burstInterval(): number {
    return this.raw.burstInterval;
  }

  get colorCurve(): ParticleCurve | null {
    return this.raw.colorCurve;
  }

  get colorEndB(): number {
    return this.raw.colorEndB;
  }

  get colorEndG(): number {
    return this.raw.colorEndG;
  }

  get colorEndR(): number {
    return this.raw.colorEndR;
  }

  get colorEndVarianceB(): number {
    return this.raw.colorEndVarianceB;
  }

  get colorEndVarianceG(): number {
    return this.raw.colorEndVarianceG;
  }

  get colorEndVarianceR(): number {
    return this.raw.colorEndVarianceR;
  }

  get colorStartB(): number {
    return this.raw.colorStartB;
  }

  get colorStartG(): number {
    return this.raw.colorStartG;
  }

  get colorStartR(): number {
    return this.raw.colorStartR;
  }

  get colorStartVarianceB(): number {
    return this.raw.colorStartVarianceB;
  }

  get colorStartVarianceG(): number {
    return this.raw.colorStartVarianceG;
  }

  get colorStartVarianceR(): number {
    return this.raw.colorStartVarianceR;
  }

  get directionX(): number {
    return this.raw.directionX;
  }

  get directionY(): number {
    return this.raw.directionY;
  }

  get directionZ(): number {
    return this.raw.directionZ;
  }

  get duration(): number {
    return this.raw.duration;
  }

  get emitterConeAngle(): number {
    return this.raw.emitterConeAngle;
  }

  get emitterDepth(): number {
    return this.raw.emitterDepth;
  }

  get emitterHeight(): number {
    return this.raw.emitterHeight;
  }

  get emitterRadius(): number {
    return this.raw.emitterRadius;
  }

  get emitterShape(): ParticleEmitterShape {
    return this.raw.emitterShape;
  }

  get emitterWidth(): number {
    return this.raw.emitterWidth;
  }

  get frameCount(): number {
    return this.raw.frameCount;
  }

  get frameRate(): number {
    return this.raw.frameRate;
  }

  get gravityX(): number {
    return this.raw.gravityX;
  }

  get gravityY(): number {
    return this.raw.gravityY;
  }

  get gravityZ(): number {
    return this.raw.gravityZ;
  }

  get lifetimeMax(): number {
    return this.raw.lifetimeMax;
  }

  get lifetimeMin(): number {
    return this.raw.lifetimeMin;
  }

  get loop(): boolean {
    return this.raw.loop;
  }

  get maxParticles(): number {
    return this.raw.maxParticles;
  }

  get regionIdMax(): number {
    return this.raw.regionIdMax;
  }

  get regionIdMin(): number {
    return this.raw.regionIdMin;
  }

  get rotationSpeedMax(): number {
    return this.raw.rotationSpeedMax;
  }

  get rotationSpeedMin(): number {
    return this.raw.rotationSpeedMin;
  }

  get scaleCurve(): ParticleCurve | null {
    return this.raw.scaleCurve;
  }

  get scaleEnd(): number {
    return this.raw.scaleEnd;
  }

  get scaleMax(): number {
    return this.raw.scaleMax;
  }

  get scaleMin(): number {
    return this.raw.scaleMin;
  }

  get spawnRate(): number {
    return this.raw.spawnRate;
  }

  get speedMax(): number {
    return this.raw.speedMax;
  }

  get speedMin(): number {
    return this.raw.speedMin;
  }

  get spread(): number {
    return this.raw.spread;
  }

  get velocityInheritance(): number {
    return this.raw.velocityInheritance;
  }

  get worldSpace(): boolean {
    return this.raw.worldSpace;
  }

  /** Return the configured alpha at the end of a particle's lifetime. */
  getAlphaEnd(): number {
    return getParticleEmitterConfigAlphaEnd(this.raw);
  }

  /** Return the configured alpha at the start of a particle's lifetime. */
  getAlphaStart(): number {
    return getParticleEmitterConfigAlphaStart(this.raw);
  }

  /** Return the configured particle burst count. */
  getBurstCount(): number {
    return getParticleEmitterConfigBurstCount(this.raw);
  }

  /** Return the configured interval between particle bursts in seconds. */
  getBurstInterval(): number {
    return getParticleEmitterConfigBurstInterval(this.raw);
  }

  /** Return the blue channel of the configured particle end color. */
  getColorEndB(): number {
    return getParticleEmitterConfigColorEndB(this.raw);
  }

  /** Return the green channel of the configured particle end color. */
  getColorEndG(): number {
    return getParticleEmitterConfigColorEndG(this.raw);
  }

  /** Return the red channel of the configured particle end color. */
  getColorEndR(): number {
    return getParticleEmitterConfigColorEndR(this.raw);
  }

  /** Return the configured end-color variance for the blue channel. */
  getColorEndVarianceB(): number {
    return getParticleEmitterConfigColorEndVarianceB(this.raw);
  }

  /** Return the configured end-color variance for the green channel. */
  getColorEndVarianceG(): number {
    return getParticleEmitterConfigColorEndVarianceG(this.raw);
  }

  /** Return the configured end-color variance for the red channel. */
  getColorEndVarianceR(): number {
    return getParticleEmitterConfigColorEndVarianceR(this.raw);
  }

  /** Return the blue channel of the configured particle start color. */
  getColorStartB(): number {
    return getParticleEmitterConfigColorStartB(this.raw);
  }

  /** Return the green channel of the configured particle start color. */
  getColorStartG(): number {
    return getParticleEmitterConfigColorStartG(this.raw);
  }

  /** Return the red channel of the configured particle start color. */
  getColorStartR(): number {
    return getParticleEmitterConfigColorStartR(this.raw);
  }

  /** Return the configured start-color variance for the blue channel. */
  getColorStartVarianceB(): number {
    return getParticleEmitterConfigColorStartVarianceB(this.raw);
  }

  /** Return the configured start-color variance for the green channel. */
  getColorStartVarianceG(): number {
    return getParticleEmitterConfigColorStartVarianceG(this.raw);
  }

  /** Return the configured start-color variance for the red channel. */
  getColorStartVarianceR(): number {
    return getParticleEmitterConfigColorStartVarianceR(this.raw);
  }

  /** Return the X component of the configured emission direction. */
  getDirectionX(): number {
    return getParticleEmitterConfigDirectionX(this.raw);
  }

  /** Return the Y component of the configured emission direction. */
  getDirectionY(): number {
    return getParticleEmitterConfigDirectionY(this.raw);
  }

  /** Return the Z component of the configured emission direction. */
  getDirectionZ(): number {
    return getParticleEmitterConfigDirectionZ(this.raw);
  }

  /** Return the configured emitter duration. */
  getDuration(): number {
    return getParticleEmitterConfigDuration(this.raw);
  }

  /** Return the configured particle emitter cone angle in radians. */
  getEmitterConeAngle(): number {
    return getParticleEmitterConfigEmitterConeAngle(this.raw);
  }

  /** Return the configured particle emitter depth. */
  getEmitterDepth(): number {
    return getParticleEmitterConfigEmitterDepth(this.raw);
  }

  /** Return the configured height of the rectangular emitter. */
  getEmitterHeight(): number {
    return getParticleEmitterConfigEmitterHeight(this.raw);
  }

  /** Return the configured particle emitter radius. */
  getEmitterRadius(): number {
    return getParticleEmitterConfigEmitterRadius(this.raw);
  }

  /** Return the configured emitter shape. */
  getEmitterShape(): ParticleEmitterShape {
    return getParticleEmitterConfigEmitterShape(this.raw);
  }

  /** Return the configured width of the rectangular emitter. */
  getEmitterWidth(): number {
    return getParticleEmitterConfigEmitterWidth(this.raw);
  }

  /** Return the configured particle animation frame count. */
  getFrameCount(): number {
    return getParticleEmitterConfigFrameCount(this.raw);
  }

  /** Return the configured particle animation frame rate. */
  getFrameRate(): number {
    return getParticleEmitterConfigFrameRate(this.raw);
  }

  /** Return the X component of the configured gravity acceleration. */
  getGravityX(): number {
    return getParticleEmitterConfigGravityX(this.raw);
  }

  /** Return the Y component of the configured gravity acceleration. */
  getGravityY(): number {
    return getParticleEmitterConfigGravityY(this.raw);
  }

  /** Return the Z component of the configured gravity acceleration. */
  getGravityZ(): number {
    return getParticleEmitterConfigGravityZ(this.raw);
  }

  /** Return the configured maximum particle lifetime. */
  getLifetimeMax(): number {
    return getParticleEmitterConfigLifetimeMax(this.raw);
  }

  /** Return the configured minimum particle lifetime. */
  getLifetimeMin(): number {
    return getParticleEmitterConfigLifetimeMin(this.raw);
  }

  /** Return whether the emitter is configured to loop. */
  getLoop(): boolean {
    return getParticleEmitterConfigLoop(this.raw);
  }

  /** Return the maximum particle count in the emitter config. */
  getMaxParticles(): number {
    return getParticleEmitterConfigMaxParticles(this.raw);
  }

  /** Return the configured maximum particle region ID. */
  getRegionIdMax(): number {
    return getParticleEmitterConfigRegionIdMax(this.raw);
  }

  /** Return the configured minimum particle region ID. */
  getRegionIdMin(): number {
    return getParticleEmitterConfigRegionIdMin(this.raw);
  }

  /** Return the configured maximum particle rotation speed in radians per second. */
  getRotationSpeedMax(): number {
    return getParticleEmitterConfigRotationSpeedMax(this.raw);
  }

  /** Return the configured minimum particle rotation speed in radians per second. */
  getRotationSpeedMin(): number {
    return getParticleEmitterConfigRotationSpeedMin(this.raw);
  }

  /** Return the configured particle scale multiplier at the end of its lifetime. */
  getScaleEnd(): number {
    return getParticleEmitterConfigScaleEnd(this.raw);
  }

  /** Return the configured maximum particle scale. */
  getScaleMax(): number {
    return getParticleEmitterConfigScaleMax(this.raw);
  }

  /** Return the configured minimum particle scale. */
  getScaleMin(): number {
    return getParticleEmitterConfigScaleMin(this.raw);
  }

  /** Return the configured particle spawn rate. */
  getSpawnRate(): number {
    return getParticleEmitterConfigSpawnRate(this.raw);
  }

  /** Return the configured maximum particle speed. */
  getSpeedMax(): number {
    return getParticleEmitterConfigSpeedMax(this.raw);
  }

  /** Return the configured minimum particle speed. */
  getSpeedMin(): number {
    return getParticleEmitterConfigSpeedMin(this.raw);
  }

  /** Return the configured angular spread in radians. */
  getSpread(): number {
    return getParticleEmitterConfigSpread(this.raw);
  }

  /** Return the configured particle velocity inheritance factor. */
  getVelocityInheritance(): number {
    return getParticleEmitterConfigVelocityInheritance(this.raw);
  }

  /** Return whether the emitter is configured to use world space. */
  getWorldSpace(): boolean {
    return getParticleEmitterConfigWorldSpace(this.raw);
  }

  /** Report problems in a particle config without modifying it — for asset-import
   *  validation, editor inspectors, or CI checks on authored effects. Returns an
   *  empty array for a clean config. Use {@link normalizeParticleEmitterConfig} to
   *  get a corrected config for safe runtime use. */
  validate(): ParticleConfigIssue[] {
    return validateParticleEmitterConfig(this.raw);
  }
}
