import { describe, expect, it } from 'vitest';

import {
  addAppearanceFlags,
  anyAppearanceFlags,
  clearAppearanceFlags,
  hasAppearanceFlags,
  removeAppearanceFlags,
} from './appearanceFlags.ts';
import { AppearanceFlags } from './contract.node-types.ts';

describe('addAppearanceFlags', () => {
  it('sets every bit of the mask and keeps the existing bits', () => {
    const flags = addAppearanceFlags(AppearanceFlags.Visible, AppearanceFlags.Alpha | AppearanceFlags.Clip);
    expect(flags).toBe(AppearanceFlags.Visible | AppearanceFlags.Alpha | AppearanceFlags.Clip);
  });
});

describe('anyAppearanceFlags', () => {
  it('is true when at least one bit of the mask is set', () => {
    expect(anyAppearanceFlags(AppearanceFlags.Alpha, AppearanceFlags.Alpha | AppearanceFlags.Clip)).toBe(true);
    expect(anyAppearanceFlags(AppearanceFlags.Visible, AppearanceFlags.Alpha | AppearanceFlags.Clip)).toBe(false);
  });
  it('reads the high Any bit through the signed 32-bit operators', () => {
    expect(anyAppearanceFlags(AppearanceFlags.Any, AppearanceFlags.Any)).toBe(true);
  });
});

describe('clearAppearanceFlags', () => {
  it('returns the empty flag set', () => {
    expect(clearAppearanceFlags()).toBe(AppearanceFlags.None);
  });
});

describe('hasAppearanceFlags', () => {
  it('is true only when every bit of the mask is set', () => {
    const flags = AppearanceFlags.Visible | AppearanceFlags.Alpha;
    expect(hasAppearanceFlags(flags, AppearanceFlags.Visible | AppearanceFlags.Alpha)).toBe(true);
    expect(hasAppearanceFlags(flags, AppearanceFlags.Visible | AppearanceFlags.Clip)).toBe(false);
  });
});

describe('removeAppearanceFlags', () => {
  it('clears every bit of the mask and keeps the others', () => {
    const flags = AppearanceFlags.Visible | AppearanceFlags.Alpha | AppearanceFlags.BlendMode;
    expect(removeAppearanceFlags(flags, AppearanceFlags.Alpha | AppearanceFlags.Clip)).toBe(
      AppearanceFlags.Visible | AppearanceFlags.BlendMode,
    );
  });
});
