import { createTween, easeLinear } from '@flighthq/sdk';

import { advanceGameTime, createGameTime, setGamePaused, setGameSpeed } from './tweens.ts';

describe('advanceGameTime', () => {
  it('moves game and real-time tweens alike while the game runs', () => {
    const { enemy, menu, time } = createTimedTargets();

    advanceGameTime(time, 500);

    expect(enemy.x).toBeCloseTo(50);
    expect(menu.x).toBeCloseTo(50);
  });
});

describe('createGameTime', () => {
  it('starts a running game clock at real speed', () => {
    const time = createGameTime();

    expect(time.gameClock.paused).toBe(false);
    expect(time.gameClock.scale).toBe(1);
    expect(time.gameTweens).not.toBe(time.realTweens);
  });
});

describe('setGamePaused', () => {
  it('stops game tweens while real-time tweens keep moving, until resumed', () => {
    const { enemy, menu, time } = createTimedTargets();
    advanceGameTime(time, 500);

    setGamePaused(time, true);
    advanceGameTime(time, 250);

    expect(enemy.x).toBeCloseTo(50);
    expect(menu.x).toBeCloseTo(75);

    setGamePaused(time, false);
    advanceGameTime(time, 100);

    expect(enemy.x).toBeCloseTo(60);
    expect(menu.x).toBeCloseTo(85);
  });
});

describe('setGameSpeed', () => {
  it('scales game time only', () => {
    const { enemy, menu, time } = createTimedTargets();

    setGameSpeed(time, 0.25);
    advanceGameTime(time, 400);

    expect(enemy.x).toBeCloseTo(10);
    expect(menu.x).toBeCloseTo(40);
  });
});

function createTimedTargets() {
  const time = createGameTime();
  const enemy = { x: 0 };
  const menu = { x: 0 };
  createTween(time.gameTweens, enemy, 1000, { x: 100 }, { ease: easeLinear });
  createTween(time.realTweens, menu, 1000, { x: 100 }, { ease: easeLinear });
  return { enemy, menu, time };
}
