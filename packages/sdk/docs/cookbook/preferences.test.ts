// @vitest-environment jsdom
import { webHostPreferences } from '@flighthq/host-web';

import { loadGameSettings, recordBestScore, saveSoundOn } from './preferences.ts';

beforeEach(() => localStorage.clear());
afterEach(() => localStorage.clear());

describe('loadGameSettings', () => {
  it('falls back to defaults on a first run', () => {
    expect(loadGameSettings(webHostPreferences.local)).toEqual({ bestScore: 0, soundOn: true });
  });

  it('reads what was saved, from browser storage', () => {
    recordBestScore(webHostPreferences.local, 12);
    saveSoundOn(webHostPreferences.local, false);

    expect(loadGameSettings(webHostPreferences.local)).toEqual({ bestScore: 12, soundOn: false });
    expect(localStorage.getItem('my-game.bestScore')).not.toBeNull();
  });
});

describe('recordBestScore', () => {
  it('saves only a score that beats the best one', () => {
    expect(recordBestScore(webHostPreferences.local, 10)).toBe(true);
    expect(recordBestScore(webHostPreferences.local, 5)).toBe(false);
    expect(recordBestScore(webHostPreferences.local, 10)).toBe(false);
    expect(recordBestScore(webHostPreferences.local, 11)).toBe(true);

    expect(loadGameSettings(webHostPreferences.local).bestScore).toBe(11);
  });
});

describe('saveSoundOn', () => {
  it('saves the sound setting', () => {
    expect(saveSoundOn(webHostPreferences.local, false)).toBe(true);
    expect(loadGameSettings(webHostPreferences.local).soundOn).toBe(false);
  });
});
