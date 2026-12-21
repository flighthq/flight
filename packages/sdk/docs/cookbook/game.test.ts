// @vitest-environment jsdom
import type { AudioDeviceHandle } from '@flighthq/sdk';
import { getTextLabelString, stopAppLoop, webHostAudioDevice } from '@flighthq/sdk';

import type { Game } from './game.ts';
import { createGame, hitTarget, startGame, updateGame } from './game.ts';
import { saveSoundOn } from './preferences.ts';

import { webHostPreferences } from '@flighthq/host-web';

let vibrate: ReturnType<typeof vi.fn>;

beforeEach(() => {
  localStorage.clear();
  vibrate = vi.fn(() => true);
  Object.defineProperty(navigator, 'vibrate', { configurable: true, value: vibrate, writable: true });
  // jsdom has no Web Audio; record what the game asks the real web audio device to do instead.
  vi.spyOn(webHostAudioDevice, 'createDevice').mockReturnValue(7 as unknown as AudioDeviceHandle);
  for (const name of AUDIO_OPERATIONS) vi.spyOn(webHostAudioDevice, name).mockImplementation((() => 1) as never);
});

afterEach(() => {
  vi.restoreAllMocks();
  delete (navigator as { vibrate?: unknown }).vibrate;
  localStorage.clear();
  document.body.replaceChildren();
});

describe('createGame', () => {
  it('puts the canvas in the container with a zero score and the saved best', () => {
    saveSoundOn(webHostPreferences.local, true);
    const game = createGame(document.body, 1);

    expect(document.body.contains(game.stage.canvas)).toBe(true);
    expect(getTextLabelString(game.scoreLabel)).toBe('Score: 0');
    expect(getTextLabelString(game.bestLabel)).toBe('Score: 0');
    expect(game.settings.soundOn).toBe(true);
  });
});

describe('hitTarget', () => {
  it('scores, saves the best, buzzes, beeps and moves the target', () => {
    const game = createSettledGame();

    hitTarget(game);

    expect(game.hits).toBe(1);
    expect(getTextLabelString(game.scoreLabel)).toBe('Score: 1');
    expect(getTextLabelString(game.bestLabel)).toBe('Score: 1');
    expect(localStorage.getItem('my-game.bestScore')).not.toBeNull();
    expect(vibrate).toHaveBeenCalledWith(20);
    expect(webHostAudioDevice.createDevice).toHaveBeenCalledTimes(1);
    expect(webHostAudioDevice.startSource).toHaveBeenCalledTimes(1);

    updateGame(game, 400);
    expect([game.target.x, game.target.y]).not.toEqual([240, 160]);
  });

  it('opens the audio device once and stays silent when sound is off', () => {
    const game = createSettledGame();
    hitTarget(game);
    hitTarget(game);
    expect(webHostAudioDevice.createDevice).toHaveBeenCalledTimes(1);
    expect(webHostAudioDevice.startSource).toHaveBeenCalledTimes(2);

    saveSoundOn(webHostPreferences.local, false);
    const quiet = createSettledGame();
    hitTarget(quiet);
    expect(webHostAudioDevice.startSource).toHaveBeenCalledTimes(2);
  });

  it('runs when a pointer presses the target, and not beside it', () => {
    const game = createSettledGame();

    pressAt(game, 20, 300);
    expect(game.hits).toBe(0);

    pressAt(game, 240, 160);
    expect(game.hits).toBe(1);
  });

  it('scores nothing once the round is over', () => {
    const game = createSettledGame();
    updateGame(game, 30_000);

    hitTarget(game);

    expect(game.remainingMs).toBe(0);
    expect(game.hits).toBe(0);
  });
});

describe('startGame', () => {
  it('starts and stops a frame loop over the web host', () => {
    const game = createGame(document.body, 1);

    const loop = startGame(game);

    expect(loop).toBeDefined();
    stopAppLoop(loop);
  });
});

describe('updateGame', () => {
  it('glides the target on game time and counts the round down', () => {
    const game = createGame(document.body, 1);

    updateGame(game, 200);
    expect(game.target.x).toBeGreaterThan(0);
    expect(game.target.x).toBeLessThan(240);

    updateGame(game, 200);
    expect([game.target.x, game.target.y]).toEqual([240, 160]);
    expect(game.remainingMs).toBe(30_000 - 400);
  });
});

function createSettledGame(): Game {
  document.body.replaceChildren();
  const game = createGame(document.body, 1);
  updateGame(game, 400);
  return game;
}

// A press at (x, y) in canvas pixels; jsdom lays the canvas out at the page origin.
function pressAt(game: Readonly<Game>, x: number, y: number): void {
  const event = new Event('pointerdown', { bubbles: true, cancelable: true });
  Object.defineProperties(event, {
    button: { value: 0 },
    buttons: { value: 1 },
    clientX: { value: x },
    clientY: { value: y },
    isPrimary: { value: true },
    pointerId: { value: 1 },
    pointerType: { value: 'mouse' },
  });
  game.stage.canvas.dispatchEvent(event);
}

const AUDIO_OPERATIONS = [
  'createBuffer',
  'createSource',
  'getDeviceTime',
  'onSourceEnded',
  'resumeDevice',
  'setSourceGain',
  'setSourcePan',
  'setSourcePlaybackRate',
  'startSource',
] as const;
