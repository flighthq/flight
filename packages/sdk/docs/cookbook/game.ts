// Recipe: a whole small game, wired to the browser.
//
// Tap the drifting target to score. Each hit plays a generated beep, buzzes the device, moves the
// target and updates the score label; the best score is saved between visits. The pieces are the other
// recipes in this folder; this file shows them connected to the real web host values from
// @flighthq/host-web.
//
//   const game = createGame(document.body, window.devicePixelRatio || 1);
//   startGame(game);
import {
  createWebInputIngressSource,
  webHostCanvas,
  webHostHaptics,
  webHostInputIngress,
  webHostLifecycle,
  webHostLoop,
  webHostPreferences,
  webHostSurfaceDisplay,
} from '@flighthq/host-web';
import type { AppLoop, AudioDeviceHandle, AudioResource, Shape, TextLabel } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeCircle,
  appendShapeEndFill,
  connectSignal,
  createAppLoop,
  createShape,
  createTween,
  easeInOutSine,
  invalidateNodeLocalTransform,
  playAudioResource,
  startAppLoop,
  stopTweens,
  webHostAudioDevice,
  setSurfaceDisplaySize,
} from '@flighthq/sdk';

import { buzzOnHit } from './haptics.ts';
import type { GamePointer } from './pointer.ts';
import { attachGamePointer, onNodePressed } from './pointer.ts';
import type { GameSettings } from './preferences.ts';
import { loadGameSettings, recordBestScore } from './preferences.ts';
import { createHealthBar, drawHealthBar } from './redraw.ts';
import type { GameStage } from './setup.ts';
import { createGameStage, renderGameStage } from './setup.ts';
import { createToneSound } from './sound.ts';
import { createScoreLabel, setScoreLabel } from './text-label.ts';
import type { GameTime } from './tweens.ts';
import { advanceGameTime, createGameTime } from './tweens.ts';

export interface Game {
  readonly beep: AudioResource;
  readonly bestLabel: TextLabel;
  readonly pointer: GamePointer;
  readonly scoreLabel: TextLabel;
  readonly settings: GameSettings;
  readonly stage: GameStage;
  readonly target: Shape;
  readonly time: GameTime;
  readonly timer: Shape;
  audioDevice: AudioDeviceHandle | null;
  hits: number;
  // Milliseconds of game time left in the round.
  remainingMs: number;
}

/** Builds the game's scene inside `container` and connects its input. Nothing moves until startGame. */
export function createGame(container: HTMLElement, pixelRatio: number): Game {
  const stage = createGameStage(webHostCanvas, GAME_WIDTH, GAME_HEIGHT, pixelRatio);
  setSurfaceDisplaySize(webHostSurfaceDisplay, stage.view.surface, GAME_WIDTH, GAME_HEIGHT);
  container.appendChild(stage.canvas);

  const target = createShape();
  appendShapeBeginFill(target, TARGET_COLOR);
  appendShapeCircle(target, 0, 0, TARGET_RADIUS);
  appendShapeEndFill(target);
  addNodeChild(stage.root, target);

  const scoreLabel = createScoreLabel(16, 12);
  addNodeChild(stage.root, scoreLabel);
  const settings = loadGameSettings(webHostPreferences.local);
  const bestLabel = createScoreLabel(16, 40);
  setScoreLabel(bestLabel, settings.bestScore);
  addNodeChild(stage.root, bestLabel);

  const timer = createHealthBar(TIMER_WIDTH, TIMER_HEIGHT);
  timer.x = GAME_WIDTH - TIMER_WIDTH - 16;
  timer.y = 18;
  invalidateNodeLocalTransform(timer);
  addNodeChild(stage.root, timer);

  const game: Game = {
    audioDevice: null,
    beep: createToneSound(880, 0.12, SAMPLE_RATE),
    bestLabel,
    hits: 0,
    pointer: attachGamePointer(webHostInputIngress, createWebInputIngressSource(stage.canvas, pixelRatio), stage),
    remainingMs: ROUND_MS,
    scoreLabel,
    settings,
    stage,
    target,
    time: createGameTime(),
    timer,
  };
  moveTarget(game, GAME_WIDTH / 2, GAME_HEIGHT / 2);
  onNodePressed(game.pointer, target, () => hitTarget(game));
  return game;
}

/** Scores a hit: the response to a press on the target. */
export function hitTarget(game: Game): void {
  if (game.remainingMs <= 0) return;
  game.hits++;
  setScoreLabel(game.scoreLabel, game.hits);
  if (recordBestScore(webHostPreferences.local, game.hits)) setScoreLabel(game.bestLabel, game.hits);
  buzzOnHit(webHostHaptics);
  if (game.settings.soundOn) {
    // The first press is the first moment a browser allows audio, so the device opens here.
    game.audioDevice ??= webHostAudioDevice.createDevice(SAMPLE_RATE);
    playAudioResource(webHostAudioDevice, game.audioDevice, game.beep);
  }
  // A deterministic hop keeps the example small; see `math` in api.txt for random sources.
  const x = TARGET_RADIUS + ((game.hits * 137) % (GAME_WIDTH - 2 * TARGET_RADIUS));
  const y = 80 + ((game.hits * 89) % (GAME_HEIGHT - 80 - TARGET_RADIUS));
  moveTarget(game, x, y);
}

/** Starts the frame loop: game time, the round timer, then a render each frame. */
export function startGame(game: Game): AppLoop {
  const loop = createAppLoop();
  connectSignal(loop.onUpdate, (deltaMs: number) => updateGame(game, deltaMs));
  connectSignal(loop.onRender, () => renderGameStage(game.stage));
  startAppLoop(webHostLoop, webHostLifecycle, loop);
  return loop;
}

/** Advances the game by one frame of `realDeltaMs` real milliseconds. */
export function updateGame(game: Game, realDeltaMs: number): void {
  advanceGameTime(game.time, realDeltaMs);
  if (game.remainingMs <= 0) return;
  game.remainingMs = Math.max(0, game.remainingMs - game.time.gameClock.deltaTime);
  drawHealthBar(game.timer, TIMER_WIDTH, TIMER_HEIGHT, game.remainingMs / ROUND_MS);
}

// Glides the target to (x, y) on game time, replacing any glide already running.
function moveTarget(game: Game, x: number, y: number): void {
  stopTweens(game.time.gameTweens, game.target);
  const tween = createTween(game.time.gameTweens, game.target, 400, { x, y }, { ease: easeInOutSine });
  connectSignal(tween.onUpdate, () => invalidateNodeLocalTransform(game.target));
}

const GAME_HEIGHT = 320;
const GAME_WIDTH = 480;
const ROUND_MS = 30_000;
const SAMPLE_RATE = 44100;
const TARGET_COLOR = 0xf1c40fff;
const TARGET_RADIUS = 24;
const TIMER_HEIGHT = 10;
const TIMER_WIDTH = 120;
