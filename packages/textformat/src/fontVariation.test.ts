// Generated from crates/flight-textformat/tests/font_variation_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import {
  FontVariationItalic,
  FontVariationOpticalSize,
  FontVariationSlant,
  FontVariationWeight,
  FontVariationWidth,
  fontVariationItalic,
  fontVariationOpticalSize,
  fontVariationSlant,
  fontVariationWeight,
  fontVariationWidth,
} from './contract.ts';
import type { FontVariation } from './contract.ts';

describe('fontVariation', () => {
  it('preserves custom axis spelling and the given value', () => {
    const variation: FontVariation = { axis: 'XTRA', value: -12.5 };
    expect(variation.axis).toEqual('XTRA');
    expect(variation.value).toEqual(-12.5);
  });
});

describe('fontVariationItalic', () => {
  it('returns the exact italic tag', () => {
    expect(fontVariationItalic()).toEqual(FontVariationItalic);
    expect(fontVariationItalic()).toEqual('ital');
  });
});

describe('fontVariationOpticalSize', () => {
  it('returns the exact optical size tag', () => {
    expect(fontVariationOpticalSize()).toEqual(FontVariationOpticalSize);
    expect(fontVariationOpticalSize()).toEqual('opsz');
  });
});

describe('fontVariationSlant', () => {
  it('returns the exact slant tag', () => {
    expect(fontVariationSlant()).toEqual(FontVariationSlant);
    expect(fontVariationSlant()).toEqual('slnt');
  });
});

describe('fontVariationWeight', () => {
  it('returns the exact weight tag', () => {
    expect(fontVariationWeight()).toEqual(FontVariationWeight);
    expect(fontVariationWeight()).toEqual('wght');
  });
});

describe('fontVariationWidth', () => {
  it('returns the exact width tag', () => {
    expect(fontVariationWidth()).toEqual(FontVariationWidth);
    expect(fontVariationWidth()).toEqual('wdth');
  });
});
