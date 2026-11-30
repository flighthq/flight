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
} from './particleEmitterConfig.ts';

describe('createParticleEmitterConfig', () => {
  it('returns defaults when called with no arguments', () => {
    const config = createParticleEmitterConfig();
    expect(config.alphaEnd).toBe(0);
    expect(config.alphaStart).toBe(1);
    expect(config.burstCount).toBe(0);
    expect(config.burstInterval).toBe(0);
    expect(config.duration).toBe(0);
    expect(config.loop).toBe(true);
    expect(config.colorEndR).toBe(1);
    expect(config.colorEndG).toBe(1);
    expect(config.colorEndB).toBe(1);
    expect(config.colorStartR).toBe(1);
    expect(config.colorStartG).toBe(1);
    expect(config.colorStartB).toBe(1);
    expect(config.directionX).toBe(0);
    expect(config.directionY).toBe(-1);
    expect(config.emitterShape).toBe('point');
    expect(config.emitterRadius).toBe(0);
    expect(config.emitterWidth).toBe(0);
    expect(config.emitterHeight).toBe(0);
    expect(config.frameCount).toBe(1);
    expect(config.frameRate).toBe(12);
    expect(config.directionZ).toBe(0);
    expect(config.emitterConeAngle).toBe(0);
    expect(config.emitterDepth).toBe(0);
    expect(config.gravityX).toBe(0);
    expect(config.gravityY).toBe(0);
    expect(config.gravityZ).toBe(0);
    expect(config.lifetimeMax).toBe(1);
    expect(config.lifetimeMin).toBe(0.5);
    expect(config.maxParticles).toBe(1000);
    expect(config.regionIdMax).toBe(1);
    expect(config.regionIdMin).toBe(0);
    expect(config.rotationSpeedMin).toBe(0);
    expect(config.rotationSpeedMax).toBe(0);
    expect(config.scaleEnd).toBe(1);
    expect(config.velocityInheritance).toBe(0);
    expect(config.worldSpace).toBe(false);
    expect(config.blendMode).toBeNull();
    expect(config.colorStartVarianceR).toBe(0);
    expect(config.colorStartVarianceG).toBe(0);
    expect(config.colorStartVarianceB).toBe(0);
    expect(config.colorEndVarianceR).toBe(0);
    expect(config.colorEndVarianceG).toBe(0);
    expect(config.colorEndVarianceB).toBe(0);
    expect(config.scaleMax).toBe(1);
    expect(config.scaleMin).toBe(1);
    expect(config.speedMax).toBe(100);
    expect(config.speedMin).toBe(50);
    expect(config.spawnRate).toBe(10);
    expect(config.spread).toBe(Math.PI);
  });

  it('overrides individual fields', () => {
    const config = createParticleEmitterConfig({ spawnRate: 60, maxParticles: 500 });
    expect(config.spawnRate).toBe(60);
    expect(config.maxParticles).toBe(500);
    expect(config.alphaEnd).toBe(0); // other fields still default
  });

  it('returns a new object each call', () => {
    const a = createParticleEmitterConfig();
    const b = createParticleEmitterConfig();
    expect(a).not.toBe(b);
  });
});

describe('getParticleEmitterConfigAlphaEnd', () => {
  it('returns the configured alphaEnd', () => {
    const config = createParticleEmitterConfig({ alphaEnd: 0.25 });
    expect(getParticleEmitterConfigAlphaEnd(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigAlphaStart', () => {
  it('returns the configured alphaStart', () => {
    const config = createParticleEmitterConfig({ alphaStart: 0.25 });
    expect(getParticleEmitterConfigAlphaStart(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigBurstCount', () => {
  it('returns the configured burstCount', () => {
    const config = createParticleEmitterConfig({ burstCount: 3 });
    expect(getParticleEmitterConfigBurstCount(config)).toBe(3);
  });
});

describe('getParticleEmitterConfigBurstInterval', () => {
  it('returns the configured burstInterval', () => {
    const config = createParticleEmitterConfig({ burstInterval: 0.75 });
    expect(getParticleEmitterConfigBurstInterval(config)).toBe(0.75);
  });
});

describe('getParticleEmitterConfigColorEndB', () => {
  it('returns the configured colorEndB', () => {
    const config = createParticleEmitterConfig({ colorEndB: 0.25 });
    expect(getParticleEmitterConfigColorEndB(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorEndG', () => {
  it('returns the configured colorEndG', () => {
    const config = createParticleEmitterConfig({ colorEndG: 0.25 });
    expect(getParticleEmitterConfigColorEndG(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorEndR', () => {
  it('returns the configured colorEndR', () => {
    const config = createParticleEmitterConfig({ colorEndR: 0.25 });
    expect(getParticleEmitterConfigColorEndR(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorEndVarianceB', () => {
  it('returns the configured colorEndVarianceB', () => {
    const config = createParticleEmitterConfig({ colorEndVarianceB: 0.25 });
    expect(getParticleEmitterConfigColorEndVarianceB(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorEndVarianceG', () => {
  it('returns the configured colorEndVarianceG', () => {
    const config = createParticleEmitterConfig({ colorEndVarianceG: 0.25 });
    expect(getParticleEmitterConfigColorEndVarianceG(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorEndVarianceR', () => {
  it('returns the configured colorEndVarianceR', () => {
    const config = createParticleEmitterConfig({ colorEndVarianceR: 0.25 });
    expect(getParticleEmitterConfigColorEndVarianceR(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartB', () => {
  it('returns the configured colorStartB', () => {
    const config = createParticleEmitterConfig({ colorStartB: 0.25 });
    expect(getParticleEmitterConfigColorStartB(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartG', () => {
  it('returns the configured colorStartG', () => {
    const config = createParticleEmitterConfig({ colorStartG: 0.25 });
    expect(getParticleEmitterConfigColorStartG(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartR', () => {
  it('returns the configured colorStartR', () => {
    const config = createParticleEmitterConfig({ colorStartR: 0.25 });
    expect(getParticleEmitterConfigColorStartR(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartVarianceB', () => {
  it('returns the configured colorStartVarianceB', () => {
    const config = createParticleEmitterConfig({ colorStartVarianceB: 0.25 });
    expect(getParticleEmitterConfigColorStartVarianceB(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartVarianceG', () => {
  it('returns the configured colorStartVarianceG', () => {
    const config = createParticleEmitterConfig({ colorStartVarianceG: 0.25 });
    expect(getParticleEmitterConfigColorStartVarianceG(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigColorStartVarianceR', () => {
  it('returns the configured colorStartVarianceR', () => {
    const config = createParticleEmitterConfig({ colorStartVarianceR: 0.25 });
    expect(getParticleEmitterConfigColorStartVarianceR(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigDirectionX', () => {
  it('returns the configured directionX', () => {
    const config = createParticleEmitterConfig({ directionX: 0.25 });
    expect(getParticleEmitterConfigDirectionX(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigDirectionY', () => {
  it('returns the configured directionY', () => {
    const config = createParticleEmitterConfig({ directionY: 0.25 });
    expect(getParticleEmitterConfigDirectionY(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigDirectionZ', () => {
  it('returns the configured directionZ', () => {
    const config = createParticleEmitterConfig({ directionZ: 0.25 });
    expect(getParticleEmitterConfigDirectionZ(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigDuration', () => {
  it('returns the configured duration', () => {
    const config = createParticleEmitterConfig({ duration: 2.5 });
    expect(getParticleEmitterConfigDuration(config)).toBe(2.5);
  });
});

describe('getParticleEmitterConfigEmitterConeAngle', () => {
  it('returns the configured emitterConeAngle', () => {
    const config = createParticleEmitterConfig({ emitterConeAngle: 0.25 });
    expect(getParticleEmitterConfigEmitterConeAngle(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigEmitterDepth', () => {
  it('returns the configured emitterDepth', () => {
    const config = createParticleEmitterConfig({ emitterDepth: 4 });
    expect(getParticleEmitterConfigEmitterDepth(config)).toBe(4);
  });
});

describe('getParticleEmitterConfigEmitterHeight', () => {
  it('returns the configured emitterHeight', () => {
    const config = createParticleEmitterConfig({ emitterHeight: 7 });
    expect(getParticleEmitterConfigEmitterHeight(config)).toBe(7);
  });
});

describe('getParticleEmitterConfigEmitterRadius', () => {
  it('returns the configured emitterRadius', () => {
    const config = createParticleEmitterConfig({ emitterRadius: 5 });
    expect(getParticleEmitterConfigEmitterRadius(config)).toBe(5);
  });
});

describe('getParticleEmitterConfigEmitterShape', () => {
  it('returns the configured emitterShape', () => {
    const config = createParticleEmitterConfig({ emitterShape: 'sphere' });
    expect(getParticleEmitterConfigEmitterShape(config)).toBe('sphere');
  });
});

describe('getParticleEmitterConfigEmitterWidth', () => {
  it('returns the configured emitterWidth', () => {
    const config = createParticleEmitterConfig({ emitterWidth: 12 });
    expect(getParticleEmitterConfigEmitterWidth(config)).toBe(12);
  });
});

describe('getParticleEmitterConfigFrameCount', () => {
  it('returns the configured frameCount', () => {
    const config = createParticleEmitterConfig({ frameCount: 6 });
    expect(getParticleEmitterConfigFrameCount(config)).toBe(6);
  });
});

describe('getParticleEmitterConfigFrameRate', () => {
  it('returns the configured frameRate', () => {
    const config = createParticleEmitterConfig({ frameRate: 24 });
    expect(getParticleEmitterConfigFrameRate(config)).toBe(24);
  });
});

describe('getParticleEmitterConfigGravityX', () => {
  it('returns the configured gravityX', () => {
    const config = createParticleEmitterConfig({ gravityX: 0.25 });
    expect(getParticleEmitterConfigGravityX(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigGravityY', () => {
  it('returns the configured gravityY', () => {
    const config = createParticleEmitterConfig({ gravityY: -9.8 });
    expect(getParticleEmitterConfigGravityY(config)).toBe(-9.8);
  });
});

describe('getParticleEmitterConfigGravityZ', () => {
  it('returns the configured gravityZ', () => {
    const config = createParticleEmitterConfig({ gravityZ: 2 });
    expect(getParticleEmitterConfigGravityZ(config)).toBe(2);
  });
});

describe('getParticleEmitterConfigLifetimeMax', () => {
  it('returns the configured lifetimeMax', () => {
    const config = createParticleEmitterConfig({ lifetimeMax: 3 });
    expect(getParticleEmitterConfigLifetimeMax(config)).toBe(3);
  });
});

describe('getParticleEmitterConfigLifetimeMin', () => {
  it('returns the configured lifetimeMin', () => {
    const config = createParticleEmitterConfig({ lifetimeMin: 0.75 });
    expect(getParticleEmitterConfigLifetimeMin(config)).toBe(0.75);
  });
});

describe('getParticleEmitterConfigLoop', () => {
  it('returns the configured loop', () => {
    const config = createParticleEmitterConfig({ loop: false });
    expect(getParticleEmitterConfigLoop(config)).toBe(false);
  });
});

describe('getParticleEmitterConfigMaxParticles', () => {
  it('returns the configured maxParticles', () => {
    const config = createParticleEmitterConfig({ maxParticles: 640 });
    expect(getParticleEmitterConfigMaxParticles(config)).toBe(640);
  });
});

describe('getParticleEmitterConfigRegionIdMax', () => {
  it('returns the configured regionIdMax', () => {
    const config = createParticleEmitterConfig({ regionIdMax: 9 });
    expect(getParticleEmitterConfigRegionIdMax(config)).toBe(9);
  });
});

describe('getParticleEmitterConfigRegionIdMin', () => {
  it('returns the configured regionIdMin', () => {
    const config = createParticleEmitterConfig({ regionIdMin: 3 });
    expect(getParticleEmitterConfigRegionIdMin(config)).toBe(3);
  });
});

describe('getParticleEmitterConfigRotationSpeedMax', () => {
  it('returns the configured rotationSpeedMax', () => {
    const config = createParticleEmitterConfig({ rotationSpeedMax: 0.75 });
    expect(getParticleEmitterConfigRotationSpeedMax(config)).toBe(0.75);
  });
});

describe('getParticleEmitterConfigRotationSpeedMin', () => {
  it('returns the configured rotationSpeedMin', () => {
    const config = createParticleEmitterConfig({ rotationSpeedMin: -0.5 });
    expect(getParticleEmitterConfigRotationSpeedMin(config)).toBe(-0.5);
  });
});

describe('getParticleEmitterConfigScaleEnd', () => {
  it('returns the configured scaleEnd', () => {
    const config = createParticleEmitterConfig({ scaleEnd: 0.25 });
    expect(getParticleEmitterConfigScaleEnd(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigScaleMax', () => {
  it('returns the configured scaleMax', () => {
    const config = createParticleEmitterConfig({ scaleMax: 1.5 });
    expect(getParticleEmitterConfigScaleMax(config)).toBe(1.5);
  });
});

describe('getParticleEmitterConfigScaleMin', () => {
  it('returns the configured scaleMin', () => {
    const config = createParticleEmitterConfig({ scaleMin: 0.5 });
    expect(getParticleEmitterConfigScaleMin(config)).toBe(0.5);
  });
});

describe('getParticleEmitterConfigSpawnRate', () => {
  it('returns the configured spawnRate', () => {
    const config = createParticleEmitterConfig({ spawnRate: 32 });
    expect(getParticleEmitterConfigSpawnRate(config)).toBe(32);
  });
});

describe('getParticleEmitterConfigSpeedMax', () => {
  it('returns the configured speedMax', () => {
    const config = createParticleEmitterConfig({ speedMax: 120 });
    expect(getParticleEmitterConfigSpeedMax(config)).toBe(120);
  });
});

describe('getParticleEmitterConfigSpeedMin', () => {
  it('returns the configured speedMin', () => {
    const config = createParticleEmitterConfig({ speedMin: 15 });
    expect(getParticleEmitterConfigSpeedMin(config)).toBe(15);
  });
});

describe('getParticleEmitterConfigSpread', () => {
  it('returns the configured spread', () => {
    const config = createParticleEmitterConfig({ spread: 0.25 });
    expect(getParticleEmitterConfigSpread(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigVelocityInheritance', () => {
  it('returns the configured velocityInheritance', () => {
    const config = createParticleEmitterConfig({ velocityInheritance: 0.25 });
    expect(getParticleEmitterConfigVelocityInheritance(config)).toBe(0.25);
  });
});

describe('getParticleEmitterConfigWorldSpace', () => {
  it('returns the configured worldSpace', () => {
    const config = createParticleEmitterConfig({ worldSpace: true });
    expect(getParticleEmitterConfigWorldSpace(config)).toBe(true);
  });
});
