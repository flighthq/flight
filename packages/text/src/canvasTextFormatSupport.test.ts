import { createTextFormatRange } from '@flighthq/textformat/contract';

import {
  computeCanvasTextLetterSpacingFallback,
  explainCanvasTextFormatSupport,
  resolveCanvasTextFormat,
  resolveCanvasTextFormatRanges,
} from './canvasTextFormatSupport.ts';

const FULL = { fontKerning: true, letterSpacing: true };
const NEITHER = { fontKerning: false, letterSpacing: false };

describe('computeCanvasTextLetterSpacingFallback', () => {
  it('adds the spacing after every code point only when the context cannot', () => {
    expect(computeCanvasTextLetterSpacingFallback('ab\u{1F600}', { letterSpacing: 3 }, NEITHER)).toBe(9);
    expect(computeCanvasTextLetterSpacingFallback('ab\u{1F600}', { letterSpacing: 3 }, FULL)).toBe(0);
    expect(computeCanvasTextLetterSpacingFallback('ab', {}, NEITHER)).toBe(0);
  });
});

describe('explainCanvasTextFormatSupport', () => {
  it('reports the properties a context carries', () => {
    expect(explainCanvasTextFormatSupport({ fontKerning: 'normal', letterSpacing: '0px' })).toEqual(FULL);
    expect(explainCanvasTextFormatSupport({ letterSpacing: '0px' })).toEqual({
      fontKerning: false,
      letterSpacing: true,
    });
    expect(explainCanvasTextFormatSupport({})).toEqual(NEITHER);
  });
});

describe('resolveCanvasTextFormat', () => {
  it('keeps the format a context applies as written', () => {
    const spaced = { kerning: false, letterSpacing: 3 };
    expect(resolveCanvasTextFormat(spaced, FULL)).toBe(spaced);
    const plain = { size: 16 };
    expect(resolveCanvasTextFormat(plain, NEITHER)).toBe(plain);
  });

  it('drops spacing and keeps kerning a context cannot honour, leaving the source untouched', () => {
    // Without letterSpacing the context draws unspaced, so layout must measure unspaced; without
    // fontKerning it kerns regardless, so layout must measure kerned pairs.
    const source = { kerning: false, letterSpacing: 3, size: 16 };
    expect(resolveCanvasTextFormat(source, NEITHER)).toEqual({
      kerning: undefined,
      letterSpacing: undefined,
      size: 16,
    });
    expect(source).toEqual({ kerning: false, letterSpacing: 3, size: 16 });
  });
});

describe('resolveCanvasTextFormatRanges', () => {
  it('returns the same ranges when nothing changes and resolves only the ranges that do', () => {
    const plain = createTextFormatRange({}, 0, 3);
    const spaced = createTextFormatRange({ letterSpacing: 2 }, 3, 6);
    const ranges = [plain, spaced];
    expect(resolveCanvasTextFormatRanges(ranges, FULL)).toBe(ranges);
    const resolved = resolveCanvasTextFormatRanges(ranges, { fontKerning: true, letterSpacing: false });
    expect(resolved[0]).toBe(plain);
    expect(resolved[1]).not.toBe(spaced);
    expect([resolved[1].start, resolved[1].end, resolved[1].format.letterSpacing]).toEqual([3, 6, undefined]);
  });
});
