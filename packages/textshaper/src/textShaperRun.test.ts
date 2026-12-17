import {
  clearShapedRun,
  createShapedRun,
  getCodePointForGlyph,
  getFontMetrics,
  getFontMetricsInto,
  getFontUnitScale,
  getGlyphExtents,
  getGlyphExtentsBatch,
  getGlyphExtentsInto,
  getGlyphIndexForCodePoint,
  getGlyphName,
  getShapedRunGlyphInto,
  initializeShapedRun,
  setShapedRunGlyphPosition,
  shapeTextRun,
  shapeTextRunInto,
} from './textShaperRun.ts';
import type { FontMetrics, GlyphExtents, HostTextShaperCapability, ShapedRun } from './textShaperTypes.ts';

const _testGlyphs = [
  { cluster: 0, glyphId: 10, xAdvance: 8, xOffset: 0, yAdvance: 0, yOffset: 0 },
  { cluster: 1, glyphId: 20, xAdvance: 7, xOffset: 0, yAdvance: 0, yOffset: 0 },
];

const _testRun: ShapedRun = {
  advanceWidth: 15,
  direction: 'LeftToRight',
  font: null,
  glyphCount: 2,
  glyphs: _testGlyphs,
  script: 'Latn',
};

const _testMetrics: FontMetrics = {
  ascent: 10,
  capHeight: 8,
  descent: 3,
  lineGap: 1,
  underlinePosition: -2,
  underlineThickness: 1,
  unitsPerEm: 1000,
  xHeight: 5,
};

const _testExtents: GlyphExtents = { height: 10, width: 6, xBearing: 0, yBearing: -8 };

function _makeFullBackend(): HostTextShaperCapability {
  return {
    getCodePointForGlyph: (id) => (id === 10 ? 65 : -1),
    getFontMetrics: () => ({ ..._testMetrics }),
    getGlyphExtents: (id) => (id === 10 ? { ..._testExtents } : null),
    getGlyphIndexForCodePoint: (cp) => (cp === 65 ? 10 : -1),
    getGlyphName: (id) => (id === 10 ? 'A' : ''),
    measureText: (text) => text.length * 8,
    shapeRun: () => ({ ..._testRun, glyphs: [..._testGlyphs] }),
  };
}

function _makeAdvancesOnlyBackend(): HostTextShaperCapability {
  return { measureText: (t) => t.length };
}

const _backend = _makeFullBackend();
const _advancesOnly = _makeAdvancesOnlyBackend();

describe('clearShapedRun', () => {
  it('resets all fields and empties the glyphs array', () => {
    const run = createShapedRun();
    (run as { advanceWidth: number }).advanceWidth = 42;
    (run.glyphs as unknown[]).push(_testGlyphs[0]);
    clearShapedRun(run);
    expect(run.advanceWidth).toBe(0);
    expect(run.glyphCount).toBe(0);
    expect(run.glyphs).toHaveLength(0);
    expect(run.direction).toBe('LeftToRight');
    expect(run.script).toBe('');
    expect(run.font).toBeNull();
  });

  it('retains the same glyphs array reference after clearing', () => {
    const run = createShapedRun();
    const arr = run.glyphs;
    clearShapedRun(run);
    expect(run.glyphs).toBe(arr);
  });
});

describe('createShapedRun', () => {
  it('returns an empty run with zero advance width', () => {
    const run = createShapedRun();
    expect(run.advanceWidth).toBe(0);
    expect(run.glyphCount).toBe(0);
    expect(run.glyphs).toHaveLength(0);
    expect(run.direction).toBe('LeftToRight');
    expect(run.font).toBeNull();
    expect(run.script).toBe('');
  });

  it('allocates a new run on each call', () => {
    expect(createShapedRun()).not.toBe(createShapedRun());
  });
});

describe('getCodePointForGlyph', () => {
  it('returns -1 when the backend does not implement getCodePointForGlyph', () => {
    expect(getCodePointForGlyph(_advancesOnly, 10, {})).toBe(-1);
  });

  it('delegates to the backend and returns the resolved code point', () => {
    expect(getCodePointForGlyph(_backend, 10, {})).toBe(65);
  });

  it('returns -1 for glyph ids the backend cannot reverse-map', () => {
    expect(getCodePointForGlyph(_backend, 999, {})).toBe(-1);
  });
});

describe('getFontMetrics', () => {
  it('returns null when the backend is advances-only (no getFontMetrics)', () => {
    expect(getFontMetrics(_advancesOnly, {})).toBeNull();
  });

  it('delegates to the backend', () => {
    const m = getFontMetrics(_backend, { size: 16 });
    expect(m).not.toBeNull();
    expect(m!.ascent).toBe(10);
    expect(m!.unitsPerEm).toBe(1000);
  });
});

describe('getFontMetricsInto', () => {
  it('returns false and does not modify out when the backend has no getFontMetrics', () => {
    const out: FontMetrics = { ..._testMetrics, ascent: 99 };
    expect(getFontMetricsInto(_advancesOnly, {}, out)).toBe(false);
    expect(out.ascent).toBe(99);
  });

  it('writes all fields into out and returns true on success', () => {
    const out = { ..._testMetrics };
    expect(getFontMetricsInto(_backend, {}, out)).toBe(true);
    expect(out.ascent).toBe(_testMetrics.ascent);
    expect(out.capHeight).toBe(_testMetrics.capHeight);
  });
});

describe('getFontUnitScale', () => {
  it('returns -1 when the backend has no getFontMetrics', () => {
    expect(getFontUnitScale(_advancesOnly, {})).toBe(-1);
  });

  it('returns size / unitsPerEm', () => {
    expect(getFontUnitScale(_backend, {})).toBeCloseTo(12 / 1000);
    expect(getFontUnitScale(_backend, { size: 20 })).toBeCloseTo(20 / 1000);
  });
});

describe('getGlyphExtents', () => {
  it('returns null when the backend is advances-only', () => {
    expect(getGlyphExtents(_advancesOnly, 10, {})).toBeNull();
  });

  it('delegates to the backend', () => {
    const e = getGlyphExtents(_backend, 10, {});
    expect(e).not.toBeNull();
    expect(e!.width).toBe(6);
  });

  it('returns null for unknown glyph ids', () => {
    expect(getGlyphExtents(_backend, 999, {})).toBeNull();
  });
});

describe('getGlyphExtentsBatch', () => {
  it('returns 0 when the backend is advances-only', () => {
    const out: GlyphExtents[] = [];
    expect(getGlyphExtentsBatch(_advancesOnly, [10], {}, out)).toBe(0);
  });

  it('resolves known glyphs and counts only those that resolved', () => {
    const out: GlyphExtents[] = [];
    const resolved = getGlyphExtentsBatch(_backend, [10, 999], {}, out);
    expect(resolved).toBe(1);
    expect(out).toHaveLength(2);
    expect(out[0].width).toBe(_testExtents.width);
  });

  it('writes zeroed extents for unknown glyphs so out is fully populated', () => {
    const out: GlyphExtents[] = [];
    getGlyphExtentsBatch(_backend, [999, 10], {}, out);
    expect(out[0]).toEqual({ height: 0, width: 0, xBearing: 0, yBearing: 0 });
    expect(out[1].height).toBe(_testExtents.height);
  });

  it('returns 0 for an empty glyph id list without touching the backend', () => {
    const out: GlyphExtents[] = [];
    expect(getGlyphExtentsBatch(_backend, [], {}, out)).toBe(0);
    expect(out).toHaveLength(0);
  });
});

describe('getGlyphExtentsInto', () => {
  it('returns false and does not modify out when the backend has no getGlyphExtents', () => {
    const out: GlyphExtents = { height: 1, width: 1, xBearing: 1, yBearing: 1 };
    expect(getGlyphExtentsInto(_advancesOnly, 10, {}, out)).toBe(false);
    expect(out.width).toBe(1);
  });

  it('writes all fields into out and returns true on success', () => {
    const out: GlyphExtents = { height: 0, width: 0, xBearing: 0, yBearing: 0 };
    expect(getGlyphExtentsInto(_backend, 10, {}, out)).toBe(true);
    expect(out.width).toBe(_testExtents.width);
    expect(out.height).toBe(_testExtents.height);
    expect(out.yBearing).toBe(_testExtents.yBearing);
  });
});

describe('getGlyphIndexForCodePoint', () => {
  it('returns -1 when the backend does not implement getGlyphIndexForCodePoint', () => {
    expect(getGlyphIndexForCodePoint(_advancesOnly, 65, {})).toBe(-1);
  });

  it('delegates to the backend and returns the glyph id', () => {
    expect(getGlyphIndexForCodePoint(_backend, 65, {})).toBe(10);
  });

  it('returns -1 for code points with no glyph in the font', () => {
    expect(getGlyphIndexForCodePoint(_backend, 0x2603, {})).toBe(-1);
  });
});

describe('getGlyphName', () => {
  it('returns an empty string when the backend does not implement getGlyphName', () => {
    expect(getGlyphName(_advancesOnly, 10, {})).toBe('');
  });

  it('delegates to the backend and returns the PostScript glyph name', () => {
    expect(getGlyphName(_backend, 10, {})).toBe('A');
  });

  it('returns an empty string for glyph ids the backend cannot name', () => {
    expect(getGlyphName(_backend, 999, {})).toBe('');
  });
});

describe('getShapedRunGlyphInto', () => {
  it('copies only active glyphs and leaves output untouched on failure', () => {
    const run = { ..._testRun, glyphs: _testGlyphs.map((glyph) => ({ ...glyph })) };
    const out = { ..._testGlyphs[0] };
    expect(getShapedRunGlyphInto(out, run, 1)).toBe(true);
    expect(out).toEqual(_testGlyphs[1]);
    run.glyphCount = 1;
    run.glyphs[1].glyphId = 99;
    expect(getShapedRunGlyphInto(out, run, 1)).toBe(false);
    run.glyphCount = 3;
    for (const index of [2, -1, 0.5, NaN]) expect(getShapedRunGlyphInto(out, run, index)).toBe(false);
    expect(out).toEqual(_testGlyphs[1]);
  });
});

describe('initializeShapedRun', () => {
  it('is the construction initializer of createShapedRun', () => {
    expect(typeof initializeShapedRun).toBe('function');
  });
});

describe('setShapedRunGlyphPosition', () => {
  it('changes position only and adjusts the inline advance', () => {
    for (const direction of ['LeftToRight', 'RightToLeft', 'TopToBottom'] as const) {
      const run = { ..._testRun, direction, glyphs: _testGlyphs.map((glyph) => ({ ...glyph })) };
      run.glyphs[1].yAdvance = 3;
      expect(setShapedRunGlyphPosition(run, 1, 9, -1, -2, 0.5)).toBe(true);
      expect(run.advanceWidth).toBe(direction === 'TopToBottom' ? 11 : 17);
      expect(run.glyphs[0]).toEqual(_testGlyphs[0]);
      expect(run.glyphs[1]).toEqual({ cluster: 1, glyphId: 20, xAdvance: 9, yAdvance: -1, xOffset: -2, yOffset: 0.5 });
    }
  });
  it('refuses unused storage and missing glyphs', () => {
    const run = { ..._testRun, glyphs: _testGlyphs.map((glyph) => ({ ...glyph })) };
    for (const [count, index] of [
      [1, 1],
      [3, 2],
      [2, -1],
      [2, 0.5],
      [2, NaN],
    ]) {
      run.glyphCount = count;
      expect(setShapedRunGlyphPosition(run, index, 9, -1, -2, 0.5)).toBe(false);
    }
    expect(run.glyphs).toEqual(_testGlyphs);
    expect(run.advanceWidth).toBe(15);
  });
});

describe('shapeTextRun', () => {
  it('returns null when the backend is advances-only (no shapeRun)', () => {
    expect(shapeTextRun(_advancesOnly, 'hi', {})).toBeNull();
  });

  it('delegates to backend.shapeRun', () => {
    const run = shapeTextRun(_backend, 'ab', {});
    expect(run).not.toBeNull();
    expect(run!.glyphCount).toBe(2);
    expect(run!.direction).toBe('LeftToRight');
  });

  it('passes options to the backend', () => {
    let capturedOptions: unknown;
    const backend: HostTextShaperCapability = {
      measureText: () => 0,
      shapeRun: (_t, _f, opts) => {
        capturedOptions = opts;
        return { ..._testRun, glyphs: [] };
      },
    };
    shapeTextRun(backend, 'x', {}, { direction: 'RightToLeft', script: 'Arab' });
    expect(capturedOptions).toMatchObject({ direction: 'RightToLeft', script: 'Arab' });
  });
});

describe('shapeTextRunInto', () => {
  it('returns false and does not modify out when the backend has no shapeRun', () => {
    const out = createShapedRun();
    expect(shapeTextRunInto(_advancesOnly, 'hi', {}, out)).toBe(false);
    expect(out.glyphCount).toBe(0);
  });

  it('writes run fields and glyphs into out, returns true', () => {
    const out = createShapedRun();
    expect(shapeTextRunInto(_backend, 'ab', {}, out)).toBe(true);
    expect(out.advanceWidth).toBe(15);
    expect(out.glyphCount).toBe(2);
    expect(out.glyphs).toHaveLength(2);
    expect(out.glyphs[0].glyphId).toBe(10);
    expect(out.script).toBe('Latn');
  });

  it('forwards options to the backend', () => {
    let capturedOptions: unknown;
    const backend: HostTextShaperCapability = {
      measureText: () => 0,
      shapeRun: (_t, _f, opts) => {
        capturedOptions = opts;
        return { ..._testRun, glyphs: [..._testGlyphs] };
      },
    };
    const out = createShapedRun();
    shapeTextRunInto(backend, 'x', {}, out, { direction: 'RightToLeft', script: 'Arab' });
    expect(capturedOptions).toMatchObject({ direction: 'RightToLeft', script: 'Arab' });
  });

  it('retains the existing glyphs array reference', () => {
    const out = createShapedRun();
    const originalGlyphs = out.glyphs;
    shapeTextRunInto(_backend, 'ab', {}, out);
    expect(out.glyphs).toBe(originalGlyphs);
  });
});
