// Recipe: saved preferences and a best score.
//
// Preferences are synchronous key/value storage over an explicit host capability: localStorage in a
// browser, the platform's settings store elsewhere. Reads take a fallback for a key that was never
// written, so a first run needs no special case. Every call returns a result record whose `reason` is
// 'ok' on success; a read whose storage is unavailable gives a null value, and a write can fail when
// storage is full or blocked.
//
// In a browser:
//
//   import { webHostPreferences } from '@flighthq/host-web';
//
//   const settings = loadGameSettings(webHostPreferences.local);
//   if (recordBestScore(webHostPreferences.local, 120)) showNewBest();
import type { HostPreferencesCapability } from '@flighthq/sdk';
import { getStorageBooleanOr, getStorageNumberOr, setStorageBoolean, setStorageNumber } from '@flighthq/sdk';

export interface GameSettings {
  readonly bestScore: number;
  readonly soundOn: boolean;
}

export function loadGameSettings(hostPreferences: Readonly<HostPreferencesCapability>): GameSettings {
  return {
    bestScore: getStorageNumberOr(hostPreferences, BEST_SCORE_KEY, 0).value ?? 0,
    soundOn: getStorageBooleanOr(hostPreferences, SOUND_ON_KEY, true).value ?? true,
  };
}

/** Saves `score` as the best score when it beats the saved one. Returns true when it did. */
export function recordBestScore(hostPreferences: Readonly<HostPreferencesCapability>, score: number): boolean {
  const best = getStorageNumberOr(hostPreferences, BEST_SCORE_KEY, 0).value ?? 0;
  if (score <= best) return false;
  return setStorageNumber(hostPreferences, BEST_SCORE_KEY, score).reason === 'ok';
}

export function saveSoundOn(hostPreferences: Readonly<HostPreferencesCapability>, soundOn: boolean): boolean {
  return setStorageBoolean(hostPreferences, SOUND_ON_KEY, soundOn).reason === 'ok';
}

// Prefix keys with the game's name: a browser shares one localStorage between every page on an origin.
const BEST_SCORE_KEY = 'my-game.bestScore';
const SOUND_ON_KEY = 'my-game.soundOn';
