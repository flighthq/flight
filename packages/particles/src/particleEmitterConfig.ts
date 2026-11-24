import type { NonEntityCreateResult } from '@flighthq/entity/contract';

import type { ParticleEmitterConfig, ParticleEmitterShape } from './types/ParticleEmitterConfig.ts';

export function createParticleEmitterConfig(
  config?: Partial<ParticleEmitterConfig>,
): NonEntityCreateResult<ParticleEmitterConfig, 'options'> {
  return {
    alphaCurve: config?.alphaCurve ?? null,
    alphaEnd: config?.alphaEnd ?? 0,
    alphaStart: config?.alphaStart ?? 1,
    blendMode: config?.blendMode ?? null,
    burstCount: config?.burstCount ?? 0,
    burstInterval: config?.burstInterval ?? 0,
    colorCurve: config?.colorCurve ?? null,
    colorEndB: config?.colorEndB ?? 1,
    colorEndG: config?.colorEndG ?? 1,
    colorEndR: config?.colorEndR ?? 1,
    colorEndVarianceB: config?.colorEndVarianceB ?? 0,
    colorEndVarianceG: config?.colorEndVarianceG ?? 0,
    colorEndVarianceR: config?.colorEndVarianceR ?? 0,
    colorStartB: config?.colorStartB ?? 1,
    colorStartG: config?.colorStartG ?? 1,
    colorStartR: config?.colorStartR ?? 1,
    colorStartVarianceB: config?.colorStartVarianceB ?? 0,
    colorStartVarianceG: config?.colorStartVarianceG ?? 0,
    colorStartVarianceR: config?.colorStartVarianceR ?? 0,
    directionX: config?.directionX ?? 0,
    directionY: config?.directionY ?? -1,
    directionZ: config?.directionZ ?? 0,
    duration: config?.duration ?? 0,
    emitterConeAngle: config?.emitterConeAngle ?? 0,
    emitterDepth: config?.emitterDepth ?? 0,
    emitterHeight: config?.emitterHeight ?? 0,
    emitterRadius: config?.emitterRadius ?? 0,
    emitterShape: config?.emitterShape ?? 'point',
    emitterWidth: config?.emitterWidth ?? 0,
    frameCount: config?.frameCount ?? 1,
    frameRate: config?.frameRate ?? 12,
    gravityX: config?.gravityX ?? 0,
    gravityY: config?.gravityY ?? 0,
    gravityZ: config?.gravityZ ?? 0,
    lifetimeMax: config?.lifetimeMax ?? 1,
    lifetimeMin: config?.lifetimeMin ?? 0.5,
    loop: config?.loop ?? true,
    maxParticles: config?.maxParticles ?? 1000,
    regionIdMax: config?.regionIdMax ?? 1,
    regionIdMin: config?.regionIdMin ?? 0,
    rotationSpeedMax: config?.rotationSpeedMax ?? 0,
    rotationSpeedMin: config?.rotationSpeedMin ?? 0,
    scaleCurve: config?.scaleCurve ?? null,
    scaleEnd: config?.scaleEnd ?? 1,
    scaleMax: config?.scaleMax ?? 1,
    scaleMin: config?.scaleMin ?? 1,
    spawnRate: config?.spawnRate ?? 10,
    speedMax: config?.speedMax ?? 100,
    speedMin: config?.speedMin ?? 50,
    spread: config?.spread ?? Math.PI,
    velocityInheritance: config?.velocityInheritance ?? 0,
    worldSpace: config?.worldSpace ?? false,
  };
}

/** Return the configured alpha at the end of a particle's lifetime. */
export function getParticleEmitterConfigAlphaEnd(config: Readonly<ParticleEmitterConfig>): number {
  return config.alphaEnd;
}

/** Return the configured alpha at the start of a particle's lifetime. */
export function getParticleEmitterConfigAlphaStart(config: Readonly<ParticleEmitterConfig>): number {
  return config.alphaStart;
}

/** Return the configured particle burst count. */
export function getParticleEmitterConfigBurstCount(config: Readonly<ParticleEmitterConfig>): number {
  return config.burstCount;
}

/** Return the configured interval between particle bursts in seconds. */
export function getParticleEmitterConfigBurstInterval(config: Readonly<ParticleEmitterConfig>): number {
  return config.burstInterval;
}

/** Return the blue channel of the configured particle end color. */
export function getParticleEmitterConfigColorEndB(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndB;
}

/** Return the green channel of the configured particle end color. */
export function getParticleEmitterConfigColorEndG(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndG;
}

/** Return the red channel of the configured particle end color. */
export function getParticleEmitterConfigColorEndR(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndR;
}

/** Return the configured end-color variance for the blue channel. */
export function getParticleEmitterConfigColorEndVarianceB(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndVarianceB;
}

/** Return the configured end-color variance for the green channel. */
export function getParticleEmitterConfigColorEndVarianceG(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndVarianceG;
}

/** Return the configured end-color variance for the red channel. */
export function getParticleEmitterConfigColorEndVarianceR(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorEndVarianceR;
}

/** Return the blue channel of the configured particle start color. */
export function getParticleEmitterConfigColorStartB(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartB;
}

/** Return the green channel of the configured particle start color. */
export function getParticleEmitterConfigColorStartG(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartG;
}

/** Return the red channel of the configured particle start color. */
export function getParticleEmitterConfigColorStartR(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartR;
}

/** Return the configured start-color variance for the blue channel. */
export function getParticleEmitterConfigColorStartVarianceB(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartVarianceB;
}

/** Return the configured start-color variance for the green channel. */
export function getParticleEmitterConfigColorStartVarianceG(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartVarianceG;
}

/** Return the configured start-color variance for the red channel. */
export function getParticleEmitterConfigColorStartVarianceR(config: Readonly<ParticleEmitterConfig>): number {
  return config.colorStartVarianceR;
}

/** Return the X component of the configured emission direction. */
export function getParticleEmitterConfigDirectionX(config: Readonly<ParticleEmitterConfig>): number {
  return config.directionX;
}

/** Return the Y component of the configured emission direction. */
export function getParticleEmitterConfigDirectionY(config: Readonly<ParticleEmitterConfig>): number {
  return config.directionY;
}

/** Return the Z component of the configured emission direction. */
export function getParticleEmitterConfigDirectionZ(config: Readonly<ParticleEmitterConfig>): number {
  return config.directionZ;
}

/** Return the configured emitter duration. */
export function getParticleEmitterConfigDuration(config: Readonly<ParticleEmitterConfig>): number {
  return config.duration;
}

/** Return the configured particle emitter cone angle in radians. */
export function getParticleEmitterConfigEmitterConeAngle(config: Readonly<ParticleEmitterConfig>): number {
  return config.emitterConeAngle;
}

/** Return the configured particle emitter depth. */
export function getParticleEmitterConfigEmitterDepth(config: Readonly<ParticleEmitterConfig>): number {
  return config.emitterDepth;
}

/** Return the configured height of the rectangular emitter. */
export function getParticleEmitterConfigEmitterHeight(config: Readonly<ParticleEmitterConfig>): number {
  return config.emitterHeight;
}

/** Return the configured particle emitter radius. */
export function getParticleEmitterConfigEmitterRadius(config: Readonly<ParticleEmitterConfig>): number {
  return config.emitterRadius;
}

/** Return the configured emitter shape. */
export function getParticleEmitterConfigEmitterShape(config: Readonly<ParticleEmitterConfig>): ParticleEmitterShape {
  return config.emitterShape;
}

/** Return the configured width of the rectangular emitter. */
export function getParticleEmitterConfigEmitterWidth(config: Readonly<ParticleEmitterConfig>): number {
  return config.emitterWidth;
}

/** Return the configured particle animation frame count. */
export function getParticleEmitterConfigFrameCount(config: Readonly<ParticleEmitterConfig>): number {
  return config.frameCount;
}

/** Return the configured particle animation frame rate. */
export function getParticleEmitterConfigFrameRate(config: Readonly<ParticleEmitterConfig>): number {
  return config.frameRate;
}

/** Return the X component of the configured gravity acceleration. */
export function getParticleEmitterConfigGravityX(config: Readonly<ParticleEmitterConfig>): number {
  return config.gravityX;
}

/** Return the Y component of the configured gravity acceleration. */
export function getParticleEmitterConfigGravityY(config: Readonly<ParticleEmitterConfig>): number {
  return config.gravityY;
}

/** Return the Z component of the configured gravity acceleration. */
export function getParticleEmitterConfigGravityZ(config: Readonly<ParticleEmitterConfig>): number {
  return config.gravityZ;
}

/** Return the configured maximum particle lifetime. */
export function getParticleEmitterConfigLifetimeMax(config: Readonly<ParticleEmitterConfig>): number {
  return config.lifetimeMax;
}

/** Return the configured minimum particle lifetime. */
export function getParticleEmitterConfigLifetimeMin(config: Readonly<ParticleEmitterConfig>): number {
  return config.lifetimeMin;
}

/** Return whether the emitter is configured to loop. */
export function getParticleEmitterConfigLoop(config: Readonly<ParticleEmitterConfig>): boolean {
  return config.loop;
}

/** Return the maximum particle count in the emitter config. */
export function getParticleEmitterConfigMaxParticles(config: Readonly<ParticleEmitterConfig>): number {
  return config.maxParticles;
}

/** Return the configured maximum particle region ID. */
export function getParticleEmitterConfigRegionIdMax(config: Readonly<ParticleEmitterConfig>): number {
  return config.regionIdMax;
}

/** Return the configured minimum particle region ID. */
export function getParticleEmitterConfigRegionIdMin(config: Readonly<ParticleEmitterConfig>): number {
  return config.regionIdMin;
}

/** Return the configured maximum particle rotation speed in radians per second. */
export function getParticleEmitterConfigRotationSpeedMax(config: Readonly<ParticleEmitterConfig>): number {
  return config.rotationSpeedMax;
}

/** Return the configured minimum particle rotation speed in radians per second. */
export function getParticleEmitterConfigRotationSpeedMin(config: Readonly<ParticleEmitterConfig>): number {
  return config.rotationSpeedMin;
}

/** Return the configured particle scale multiplier at the end of its lifetime. */
export function getParticleEmitterConfigScaleEnd(config: Readonly<ParticleEmitterConfig>): number {
  return config.scaleEnd;
}

/** Return the configured maximum particle scale. */
export function getParticleEmitterConfigScaleMax(config: Readonly<ParticleEmitterConfig>): number {
  return config.scaleMax;
}

/** Return the configured minimum particle scale. */
export function getParticleEmitterConfigScaleMin(config: Readonly<ParticleEmitterConfig>): number {
  return config.scaleMin;
}

/** Return the configured particle spawn rate. */
export function getParticleEmitterConfigSpawnRate(config: Readonly<ParticleEmitterConfig>): number {
  return config.spawnRate;
}

/** Return the configured maximum particle speed. */
export function getParticleEmitterConfigSpeedMax(config: Readonly<ParticleEmitterConfig>): number {
  return config.speedMax;
}

/** Return the configured minimum particle speed. */
export function getParticleEmitterConfigSpeedMin(config: Readonly<ParticleEmitterConfig>): number {
  return config.speedMin;
}

/** Return the configured angular spread in radians. */
export function getParticleEmitterConfigSpread(config: Readonly<ParticleEmitterConfig>): number {
  return config.spread;
}

/** Return the configured particle velocity inheritance factor. */
export function getParticleEmitterConfigVelocityInheritance(config: Readonly<ParticleEmitterConfig>): number {
  return config.velocityInheritance;
}

/** Return whether the emitter is configured to use world space. */
export function getParticleEmitterConfigWorldSpace(config: Readonly<ParticleEmitterConfig>): boolean {
  return config.worldSpace;
}
