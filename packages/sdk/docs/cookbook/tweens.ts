// Recipe: tweens on game time and on real time.
//
// A game usually runs two clocks. Gameplay (a moving enemy, a cooldown) runs on game time, which
// pauses with the game and can be slowed for a slow-motion effect. Interface animation (a menu sliding
// in, a button pulse) runs on real time, so it keeps moving while the game is paused. Flight has no
// global clock: give each kind of tween its own TweenManager and advance each by the delta it should
// see. A Clock turns the loop's real delta into a scaled, pausable game delta.
//
// Durations and deltas are milliseconds.
//
// In a browser:
//
//   import { webHostLifecycle, webHostLoop } from '@flighthq/host-web';
//   import { connectSignal, createAppLoop, startAppLoop } from '@flighthq/sdk';
//
//   const time = createGameTime();
//   const loop = createAppLoop();
//   connectSignal(loop.onUpdate, (deltaMs) => advanceGameTime(time, deltaMs));
//   connectSignal(loop.onRender, () => renderGameStage(stage));
//   startAppLoop(webHostLoop, webHostLifecycle, loop);
import type { Clock, TweenManager } from '@flighthq/sdk';
import {
  advanceClock,
  createClock,
  createTweenManager,
  pauseClock,
  resumeClock,
  setClockScale,
  updateTweens,
} from '@flighthq/sdk';

export interface GameTime {
  // Scaled, pausable time for gameplay.
  readonly gameClock: Clock;
  // Tweens that move with the game: they stop while it is paused and slow down with it.
  readonly gameTweens: TweenManager;
  // Tweens for the interface: they always run at real time.
  readonly realTweens: TweenManager;
}

/** Advances both kinds of tween by one frame of `realDeltaMs` real milliseconds. */
export function advanceGameTime(time: Readonly<GameTime>, realDeltaMs: number): void {
  advanceClock(time.gameClock, realDeltaMs);
  updateTweens(time.gameTweens, time.gameClock.deltaTime);
  updateTweens(time.realTweens, realDeltaMs);
}

export function createGameTime(): GameTime {
  return { gameClock: createClock(), gameTweens: createTweenManager(), realTweens: createTweenManager() };
}

/** Pauses or resumes game time; real-time tweens are unaffected. */
export function setGamePaused(time: Readonly<GameTime>, paused: boolean): void {
  if (paused) pauseClock(time.gameClock);
  else resumeClock(time.gameClock);
}

/** Runs game time at `scale` times real time (0.25 for slow motion, 1 for normal). */
export function setGameSpeed(time: Readonly<GameTime>, scale: number): void {
  setClockScale(time.gameClock, scale);
}
