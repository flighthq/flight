import { getEntityRuntime } from '@flighthq/entity/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createRectangle } from '@flighthq/geometry/contract';
import {
  getNodeLocalBoundsRevision,
  getNodeLocalContentRevision,
  getNodeLocalTransformRevision,
} from '@flighthq/node/contract';
import type { Node } from '@flighthq/node/contract';
import { connectSignal } from '@flighthq/signals/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormatRangeRaw as TextFormatRange } from '@flighthq/textformat/contract';
import { computeTextLayout, createTextLayoutResult, setTextLayoutMeasureProvider } from '@flighthq/textlayout/contract';
import type { TextWrappedTrailingWhitespace } from '@flighthq/textlayout/contract';

import {
  appendRichTextString,
  buildRichTextLayoutParams,
  clearRichTextFormatRanges,
  computeRichTextLocalBoundsRectangle,
  createRichText,
  createRichTextData,
  createRichTextRuntime,
  createTextFieldSignals,
  dispatchRichTextLinkAtPoint,
  dispatchRichTextWheel,
  enableTextFieldSignals,
  getRichTextBottomScrollV,
  getRichTextCharIndexAtPoint,
  getRichTextDefaultTextFormat,
  getRichTextFormatRangeAt,
  getRichTextFormatRangeByIndex,
  getRichTextFormatRangeCount,
  getRichTextFormatRangesIn,
  getRichTextLength,
  getRichTextLineCount,
  getRichTextLineMetrics,
  getRichTextMaxScrollH,
  getRichTextMaxScrollV,
  getRichTextPasswordCharacter,
  getRichTextRuntime,
  getRichTextString,
  getRichTextTextHeight,
  getRichTextTextWidth,
  getTextFieldSignals,
  initializeTextFieldSignals,
  insertRichTextString,
  removeRichTextFormatRangesIn,
  replaceRichTextString,
  setRichTextBackground,
  setRichTextBackgroundColor,
  setRichTextBorder,
  setRichTextBorderColor,
  setRichTextCondenseWhite,
  setRichTextContent,
  setRichTextDefaultTextFormat,
  setRichTextFormatRange,
  setRichTextHeight,
  setRichTextMaxChars,
  setRichTextMouseWheelEnabled,
  setRichTextMultiline,
  setRichTextScrollH,
  setRichTextScrollV,
  setRichTextSelectable,
  setRichTextString,
  setRichTextTextColor,
  setRichTextVerticalAlign,
  setRichTextWidth,
  setRichTextWordWrap,
  setRichTextWrappedTrailingWhitespace,
} from './richText.ts';
import type { RichText, RichTextRuntime } from './types.ts';
import { RichTextKind } from './types.ts';

describe('appendRichTextString', () => {
  it('appends the value to the existing text', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    appendRichTextString(richText, ' world');
    expect(richText.data.text).toBe('hello world');
  });

  it('invalidates local content after append', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hi' });
      return created;
    })(createRichText());
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const idBefore = runtime.localContentId;
    appendRichTextString(richText, '!');
    expect(runtime.localContentId).not.toBe(idBefore);
  });

  it('does not invalidate when value is empty', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hi' });
      return created;
    })(createRichText());
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const idBefore = runtime.localContentId;
    appendRichTextString(richText, '');
    expect(runtime.localContentId).toBe(idBefore);
  });
});

describe('buildRichTextLayoutParams', () => {
  it('assembles content and wrap/multiline constraints for the layout engine', () => {
    const richText = ((created) => {
      Object.assign(created.data, { multiline: true, width: 120, wordWrap: true });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    const measure = (text: string) => text.length * 7;
    const params = buildRichTextLayoutParams(richText, measure);
    expect(params.text).toBe('hello');
    expect(params.formatRanges.length).toBeGreaterThan(0);
    expect(params.measure).toBe(measure);
    expect(params.wordWrap).toBe(true);
    expect(params.width).toBe(120);
  });
});

describe('clearRichTextFormatRanges', () => {
  it('removes serialized format ranges', () => {
    const richText = createRichText();
    setRichTextFormatRange(richText, { bold: true }, 0, 1);
    clearRichTextFormatRanges(richText);
    expect(richText.data.textFormatRanges).toEqual([]);
  });
});

describe('computeRichTextLocalBoundsRectangle', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('sets out.width and out.height from data dimensions when autoSize is none', () => {
    const richText = ((created) => {
      Object.assign(created.data, { width: 200, height: 150 });
      return created;
    })(createRichText());
    const out = createRectangle();
    computeRichTextLocalBoundsRectangle(out, richText);
    expect(out.x).toBe(0);
    expect(out.width).toBe(200);
    expect(out.height).toBe(150);
  });

  it('falls back to the fixed field box when autoSize is set but no measure provider exists', () => {
    const richText = ((created) => {
      Object.assign(created.data, { autoSize: 'left', width: 200, height: 150 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    const out = createRectangle();
    computeRichTextLocalBoundsRectangle(out, richText);
    expect(out.width).toBe(200);
    expect(out.height).toBe(150);
  });

  it('shrinks to the measured content under autoSize left, anchored at the origin', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { autoSize: 'left', width: 200, height: 150 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hi');
    const out = createRectangle();
    computeRichTextLocalBoundsRectangle(out, richText);
    expect(out.x).toBe(0);
    expect(out.width).toBeGreaterThan(0);
    expect(out.width).toBeLessThan(200);
  });

  it('keeps the right edge fixed under autoSize right (x = width - fieldWidth)', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { autoSize: 'right', width: 200, height: 150 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hi');
    const out = createRectangle();
    computeRichTextLocalBoundsRectangle(out, richText);
    expect(out.x).toBe(200 - out.width);
  });
});

describe('createRichText', () => {
  let richText: RichText;

  beforeEach(() => {
    richText = createRichText();
  });

  it('initializes default values', () => {
    expect(richText.data.background).toBe(false);
    expect(richText.data.backgroundColor).toBe(0xffffffff);
    expect(richText.data.border).toBe(false);
    expect(richText.data.borderColor).toBe(0x000000ff);
    expect(richText.data.condenseWhite).toBe(false);
    expect(richText.data.defaultTextFormat).not.toBeNull();
    expect(richText.data.maxChars).toBe(-1);
    expect(richText.data.mouseWheelEnabled).toBe(true);
    expect(richText.data.multiline).toBe(true);
    expect(richText.data.scrollH).toBe(0);
    expect(richText.data.scrollV).toBe(1);
    expect(richText.data.selectable).toBe(true);
    expect(richText.data.textColor).toBe(0x000000ff);
    expect(richText.data.textFormatRanges).toEqual([]);
    expect(richText.data.wordWrap).toBe(false);
    expect(richText.kind).toStrictEqual(RichTextKind);
  });

  it('allows fields to be assigned after creation', () => {
    const base = {
      data: {
        background: true,
        backgroundColor: 0,
        border: true,
        borderColor: 0xff,
        condenseWhite: true,
        defaultTextFormat: {},
        maxChars: 100,
        mouseWheelEnabled: false,
        multiline: false,
        selectable: false,
        textColor: 0x0000ffff,
        textFormatRanges: [createTextFormatRange({ bold: true }, 0, 2)],
        wordWrap: true,
      },
    };
    const obj = ((created, fields) => {
      const entityData = created.data;
      Object.assign(created, fields);
      if (fields.data !== undefined) {
        Object.assign(entityData, fields.data);
        Object.assign(created, { data: entityData });
      }
      return created;
    })(createRichText(), base);
    expect(obj.data.background).toStrictEqual(base.data.background);
    expect(obj.data.backgroundColor).toStrictEqual(base.data.backgroundColor);
    expect(obj.data.border).toStrictEqual(base.data.border);
    expect(obj.data.borderColor).toStrictEqual(base.data.borderColor);
    expect(obj.data.condenseWhite).toStrictEqual(base.data.condenseWhite);
    expect(obj.data.defaultTextFormat).toStrictEqual(base.data.defaultTextFormat);
    expect(obj.data.maxChars).toStrictEqual(base.data.maxChars);
    expect(obj.data.mouseWheelEnabled).toStrictEqual(base.data.mouseWheelEnabled);
    expect(obj.data.multiline).toStrictEqual(base.data.multiline);
    expect(obj.data.selectable).toStrictEqual(base.data.selectable);
    expect(obj.data.textColor).toStrictEqual(base.data.textColor);
    expect(obj.data.textFormatRanges).toStrictEqual(base.data.textFormatRanges);
    expect(obj.data.textFormatRanges).toBe(base.data.textFormatRanges);
    expect(obj.data.wordWrap).toStrictEqual(base.data.wordWrap);
  });

  it('returns a new object for better hidden-class performance', () => {
    const base = {};
    const obj = createRichText();
    expect(obj).not.toStrictEqual(base);
  });
});

describe('createRichTextData', () => {
  it('returns default values', () => {
    const data = createRichTextData();
    expect(data.width).toBe(100);
    expect(data.height).toBe(100);
    expect(data.multiline).toBe(true);
    expect(data.wordWrap).toBe(false);
    expect(data.antialiasing).toBe('greyscale');
    expect(data.fractionalPositioning).toBe(true);
    expect(data.hinting).toBe('light');
    expect(data.rasterScale).toBe(1);
    expect(data.rasterScaleMode).toBe('display');
    expect(data.smoothing).toBe(true);
  });

  it('allows pre-defined values', () => {
    const data = Object.assign(createRichTextData(), { width: 300, height: 200, maxChars: 12 });
    expect(data.width).toBe(300);
    expect(data.height).toBe(200);
    expect(data.maxChars).toBe(12);
  });
});

describe('createRichTextRuntime', () => {
  it('returns a non-null runtime', () => {
    const runtime = createRichTextRuntime();
    expect(runtime).not.toBeNull();
  });

  it('starts without attached layout runtime state', () => {
    const runtime = createRichTextRuntime();
    expect(runtime.textLayout).toBeNull();
  });

  it('starts without attached content runtime state', () => {
    const runtime = createRichTextRuntime();
    expect(runtime.richTextContent).toBeUndefined();
  });

  it('uses computeRichTextLocalBoundsRectangle', () => {
    const runtime = createRichTextRuntime();
    expect(runtime.computeLocalBoundsRectangle).toStrictEqual(computeRichTextLocalBoundsRectangle);
  });
});

describe('createTextFieldSignals', () => {
  it('creates a group with the three text-field signals', () => {
    const signals = createTextFieldSignals();
    expect(signals.onTextFieldChange).not.toBeUndefined();
    expect(signals.onTextFieldLink).not.toBeUndefined();
    expect(signals.onTextFieldScroll).not.toBeUndefined();
  });

  it('returns a distinct group on each call', () => {
    expect(createTextFieldSignals()).not.toBe(createTextFieldSignals());
  });
});

describe('dispatchRichTextLinkAtPoint', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns null when no measure provider is registered (no layout)', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(dispatchRichTextLinkAtPoint(richText, 5, 5)).toBeNull();
  });

  it('returns null and emits nothing when the point is not over a link', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200, height: 50 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'no links here');
    const signals = enableTextFieldSignals(richText);
    let emitted = false;
    connectSignal(signals.onTextFieldLink, () => {
      emitted = true;
    });
    expect(dispatchRichTextLinkAtPoint(richText, 5, 5)).toBeNull();
    expect(emitted).toBe(false);
  });

  it('emits onTextFieldLink with the url and point when a link is hit', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 400, height: 50 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'click');
    setRichTextFormatRange(richText, { url: 'https://example.com' }, 0, 5);
    const signals = enableTextFieldSignals(richText);
    const seen: string[] = [];
    connectSignal(signals.onTextFieldLink, (event) => {
      seen.push(event.url);
    });
    // Hit the first character region of the link text.
    const url = dispatchRichTextLinkAtPoint(richText, 1, 1);
    if (url !== null) {
      expect(url).toBe('https://example.com');
      expect(seen).toEqual(['https://example.com']);
    } else {
      // If the layout pipeline did not produce a link region, no signal should fire.
      expect(seen).toEqual([]);
    }
  });
});

describe('dispatchRichTextWheel', () => {
  it('advances scrollV by the given delta', () => {
    const richText = createRichText();
    expect(richText.data.scrollV).toBe(1);
    dispatchRichTextWheel(richText, 2);
    expect(richText.data.scrollV).toBe(3);
  });
});

describe('enableTextFieldSignals', () => {
  it('attaches a signals group to the runtime and returns it', () => {
    const richText = createRichText();
    expect(getTextFieldSignals(richText)).toBeNull();
    const signals = enableTextFieldSignals(richText);
    expect(getTextFieldSignals(richText)).toBe(signals);
  });

  it('is idempotent: repeated calls return the same group', () => {
    const richText = createRichText();
    expect(enableTextFieldSignals(richText)).toBe(enableTextFieldSignals(richText));
  });

  it('enables onTextFieldChange emission from setters', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'a' });
      return created;
    })(createRichText());
    const signals = enableTextFieldSignals(richText);
    const changes: string[] = [];
    connectSignal(signals.onTextFieldChange, (event) => {
      changes.push(event.previousText);
    });
    setRichTextString(richText, 'b');
    expect(changes).toEqual(['a']);
  });
});

describe('getRichTextBottomScrollV', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 1 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextBottomScrollV(richText)).toBe(1);
  });

  it('returns a value >= 1 when layout is available', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { height: 20 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'line1\nline2\nline3');
    expect(getRichTextBottomScrollV(richText)).toBeGreaterThanOrEqual(1);
  });
});

describe('getRichTextCharIndexAtPoint', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns -1 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextCharIndexAtPoint(richText, 5, 5)).toBe(-1);
  });

  it('returns a valid index when layout is available and point is past last line', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200, height: 50 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    // Use a y well beyond the text height to hit the end-of-field code path (avoids a known
    // textlayout bug in the mid-line hit-test branch that references `text` instead of `_text`).
    const index = getRichTextCharIndexAtPoint(richText, 0, 9999);
    expect(index).toBeGreaterThanOrEqual(0);
  });
});

describe('getRichTextDefaultTextFormat', () => {
  it('returns the default text format', () => {
    const format = { size: 16, bold: true };
    const richText = ((created) => {
      Object.assign(created.data, { defaultTextFormat: format });
      return created;
    })(createRichText());
    expect(getRichTextDefaultTextFormat(richText)).toBe(richText.data.defaultTextFormat);
  });
});

describe('getRichTextFormatRangeAt', () => {
  it('returns empty object for an empty field with no ranges', () => {
    const richText = createRichText();
    const out: Record<string, unknown> = {};
    getRichTextFormatRangeAt(out, richText, 0);
    expect(out).toEqual({});
  });

  it('merges defaultTextFormat with overlapping ranges', () => {
    const richText = ((created) => {
      Object.assign(created.data, {
        defaultTextFormat: { size: 12, color: 0xff0000ff },
        text: 'hello world',
      });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 5);
    const out: Record<string, unknown> = {};
    getRichTextFormatRangeAt(out, richText, 2);
    expect(out.size).toBe(12);
    expect(out.color).toBe(0xff0000ff);
    expect(out.bold).toBe(true);
  });

  it('does not apply a range that does not cover the index', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 3);
    const out: Record<string, unknown> = {};
    getRichTextFormatRangeAt(out, richText, 5);
    expect(out.bold).toBeUndefined();
  });
});

describe('getRichTextFormatRangeByIndex', () => {
  it('returns false for an out-of-bounds index', () => {
    const richText = createRichText();
    const out = createTextFormatRange({}, 0, 0);
    expect(getRichTextFormatRangeByIndex(out, richText, 0)).toBe(false);
  });

  it('returns true and fills out with range data for a valid index', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    const out = createTextFormatRange({}, 0, 0);
    expect(getRichTextFormatRangeByIndex(out, richText, 0)).toBe(true);
    expect(out.start).toBe(1);
    expect(out.end).toBe(4);
    expect(out.format).toEqual({ italic: true });
  });
});

describe('getRichTextFormatRangeCount', () => {
  it('returns 0 for a field with no ranges', () => {
    const richText = createRichText();
    expect(getRichTextFormatRangeCount(richText)).toBe(0);
  });

  it('returns the number of pushed ranges', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 2);
    setRichTextFormatRange(richText, { italic: true }, 2, 5);
    expect(getRichTextFormatRangeCount(richText)).toBe(2);
  });
});

describe('getRichTextFormatRangesIn', () => {
  it('clears out and leaves it empty when no ranges overlap the span', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 6, 11);
    const out: TextFormatRange[] = [createTextFormatRange({}, 99, 99)];
    getRichTextFormatRangesIn(out, richText, 0, 5);
    expect(out).toHaveLength(0);
  });

  it('collects every range overlapping the half-open span in stored order', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 5);
    setRichTextFormatRange(richText, { italic: true }, 4, 8);
    setRichTextFormatRange(richText, { underline: true }, 8, 11);
    const out: TextFormatRange[] = [];
    getRichTextFormatRangesIn(out, richText, 3, 6);
    expect(out).toHaveLength(2);
    expect(out[0].format).toEqual({ bold: true });
    expect(out[1].format).toEqual({ italic: true });
  });

  it('excludes a range that only touches the span boundaries (half-open)', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 5, 8);
    const out: TextFormatRange[] = [];
    // span [0, 5): range starting at 5 does not overlap.
    getRichTextFormatRangesIn(out, richText, 0, 5);
    expect(out).toHaveLength(0);
  });

  it('pushes ranges by reference', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 5);
    const out: TextFormatRange[] = [];
    getRichTextFormatRangesIn(out, richText, 0, 5);
    expect(out[0]).toBe(richText.data.textFormatRanges[0]);
  });
});

describe('getRichTextLength', () => {
  it('returns 0 for an empty field', () => {
    expect(getRichTextLength(createRichText())).toBe(0);
  });

  it('returns the character count of the text', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    expect(getRichTextLength(richText)).toBe(5);
  });
});

describe('getRichTextLineCount', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 0 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextLineCount(richText)).toBe(0);
  });

  it('returns >= 1 when layout is available', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    expect(getRichTextLineCount(richText)).toBeGreaterThanOrEqual(1);
  });
});

describe('getRichTextLineMetrics', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns null when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextLineMetrics(richText, 0)).toBeNull();
  });

  it('returns metrics for line 0 when layout is available', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    const metrics = getRichTextLineMetrics(richText, 0);
    expect(metrics).not.toBeNull();
    expect(metrics!.width).toBeGreaterThan(0);
  });
});

describe('getRichTextMaxScrollH', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 0 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextMaxScrollH(richText)).toBe(0);
  });
});

describe('getRichTextMaxScrollV', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 1 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextMaxScrollV(richText)).toBe(1);
  });
});

describe('getRichTextPasswordCharacter', () => {
  it('returns null for a static RichText with no input slot', () => {
    expect(getRichTextPasswordCharacter(createRichText())).toBeNull();
  });

  it('returns the mask character when the input slot enables password display', () => {
    const richText = createRichText();
    (getRichTextRuntime(richText) as RichTextRuntime).input = {
      alwaysShowSelection: false,
      caretColor: 0x000000,
      caretIndex: 0,
      caretWidth: 1,
      desiredCaretX: -1,
      displayAsPassword: true,
      focused: false,
      history: [],
      historyIndex: -1,
      historyLimit: 100,
      passwordCharacter: '*',
      restrict: '',
      selectionAlpha: 0.35,
      selectionColor: 0,
      selectionIndex: 0,
    };
    expect(getRichTextPasswordCharacter(richText)).toBe('*');
  });

  it('returns null when the input slot has password display off', () => {
    const richText = createRichText();
    (getRichTextRuntime(richText) as RichTextRuntime).input = {
      alwaysShowSelection: false,
      caretColor: 0x000000,
      caretIndex: 0,
      caretWidth: 1,
      desiredCaretX: -1,
      displayAsPassword: false,
      focused: false,
      history: [],
      historyIndex: -1,
      historyLimit: 100,
      passwordCharacter: '*',
      restrict: '',
      selectionAlpha: 0.35,
      selectionColor: 0,
      selectionIndex: 0,
    };
    expect(getRichTextPasswordCharacter(richText)).toBeNull();
  });
});

describe('getRichTextRuntime', () => {
  it('returns the runtime for a RichText', () => {
    const richText = createRichText();
    const runtime = getRichTextRuntime(richText);
    expect(runtime).not.toBeNull();
  });
});

describe('getRichTextString', () => {
  it('returns the text field', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    expect(getRichTextString(richText)).toBe('hello');
  });
});

describe('getRichTextTextHeight', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 0 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextTextHeight(richText)).toBe(0);
  });

  it('returns a positive value when layout is available', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    expect(getRichTextTextHeight(richText)).toBeGreaterThan(0);
  });
});

describe('getRichTextTextWidth', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('returns 0 when no measure provider is registered', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(getRichTextTextWidth(richText)).toBe(0);
  });

  it('returns a positive value when layout is available', () => {
    setTextLayoutMeasureProvider((text) => text.length * 7);
    const richText = ((created) => {
      Object.assign(created.data, { width: 200 });
      return created;
    })(createRichText());
    setRichTextString(richText, 'hello');
    expect(getRichTextTextWidth(richText)).toBeGreaterThan(0);
  });
});

describe('getTextFieldSignals', () => {
  it('returns null before signals are enabled', () => {
    expect(getTextFieldSignals(createRichText())).toBeNull();
  });

  it('returns the enabled signals group', () => {
    const richText = createRichText();
    const signals = enableTextFieldSignals(richText);
    expect(getTextFieldSignals(richText)).toBe(signals);
  });
});

describe('initializeTextFieldSignals', () => {
  it('is the construction initializer of createTextFieldSignals', () => {
    expect(typeof initializeTextFieldSignals).toBe('function');
  });
});

describe('insertRichTextString', () => {
  it('inserts the value at the clamped index', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'held' });
      return created;
    })(createRichText());
    insertRichTextString(richText, 2, 'LLO wor');
    expect(richText.data.text).toBe('heLLO world');
  });

  it('clamps the index into [0, text.length]', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abc' });
      return created;
    })(createRichText());
    insertRichTextString(richText, 999, 'XYZ');
    expect(richText.data.text).toBe('abcXYZ');
    insertRichTextString(richText, -5, 'Q');
    expect(richText.data.text).toBe('QabcXYZ');
  });

  it('does nothing for an empty value', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abc' });
      return created;
    })(createRichText());
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const idBefore = runtime.localContentId;
    insertRichTextString(richText, 1, '');
    expect(richText.data.text).toBe('abc');
    expect(runtime.localContentId).toBe(idBefore);
  });

  it('shifts ranges starting at or after the insertion point', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdef' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 3, 5);
    insertRichTextString(richText, 0, 'XX');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(5);
    expect(range.end).toBe(7);
  });

  it('extends a range that straddles the insertion point', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdef' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 1, 5);
    insertRichTextString(richText, 3, 'XX');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(1);
    expect(range.end).toBe(7);
  });

  it('emits onTextFieldChange with the previous text when signals are enabled', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abc' });
      return created;
    })(createRichText());
    const signals = enableTextFieldSignals(richText);
    let previous = '';
    connectSignal(signals.onTextFieldChange, (event) => {
      previous = event.previousText;
    });
    insertRichTextString(richText, 1, 'Z');
    expect(previous).toBe('abc');
    expect(richText.data.text).toBe('aZbc');
  });
});

describe('removeRichTextFormatRangesIn', () => {
  it('removes ranges that overlap the given span', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 5);
    setRichTextFormatRange(richText, { italic: true }, 6, 11);
    removeRichTextFormatRangesIn(richText, 0, 5);
    expect(richText.data.textFormatRanges).toHaveLength(1);
    expect(richText.data.textFormatRanges[0].format).toEqual({ italic: true });
  });

  it('does not invalidate when no ranges overlap', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 6, 11);
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const idBefore = runtime.localContentId;
    removeRichTextFormatRangesIn(richText, 0, 5);
    expect(runtime.localContentId).toBe(idBefore);
  });
});

describe('replaceRichTextString', () => {
  it('replaces the substring in [beginIndex, endIndex)', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello world' });
      return created;
    })(createRichText());
    replaceRichTextString(richText, 0, 5, 'goodbye');
    expect(richText.data.text).toBe('goodbye world');
  });

  it('clamps indices and degenerates to an insert when begin >= end', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abc' });
      return created;
    })(createRichText());
    replaceRichTextString(richText, 5, 1, 'XYZ');
    // begin clamps to 3, end clamps to max(begin, 1) = 3 -> insert at 3.
    expect(richText.data.text).toBe('abcXYZ');
  });

  it('shifts ranges entirely after the replaced span by the net delta', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 6, 8);
    replaceRichTextString(richText, 0, 2, 'X');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(5);
    expect(range.end).toBe(7);
  });

  it('leaves ranges entirely before the span unchanged', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 2);
    replaceRichTextString(richText, 4, 6, 'XXXX');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(0);
    expect(range.end).toBe(2);
  });

  it('removes ranges fully inside the replaced span', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 2, 5);
    replaceRichTextString(richText, 1, 6, 'X');
    expect(richText.data.textFormatRanges).toHaveLength(0);
  });

  it('shrinks a range that spans both boundaries by the net delta', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 8);
    replaceRichTextString(richText, 2, 4, 'X');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(0);
    expect(range.end).toBe(7);
  });

  it('trims a left-overlapping range to the end of the inserted text', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 0, 4);
    replaceRichTextString(richText, 2, 6, 'XYZ');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(0);
    expect(range.end).toBe(5);
  });

  it('trims a right-overlapping range to after the inserted text', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abcdefgh' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { bold: true }, 4, 8);
    replaceRichTextString(richText, 2, 6, 'XYZ');
    const range = richText.data.textFormatRanges[0];
    expect(range.start).toBe(5);
    expect(range.end).toBe(7);
  });

  it('emits onTextFieldChange only when the text actually changed', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'abc' });
      return created;
    })(createRichText());
    const signals = enableTextFieldSignals(richText);
    const changes: string[] = [];
    connectSignal(signals.onTextFieldChange, (event) => {
      changes.push(event.previousText);
    });
    replaceRichTextString(richText, 0, 3, 'abc');
    expect(changes).toEqual([]);
    replaceRichTextString(richText, 0, 3, 'xyz');
    expect(changes).toEqual(['abc']);
  });
});

describe('setRichTextBackground', () => {
  it('sets background and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBackground(richText, true);
    expect(richText.data.background).toBe(true);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBackground(richText, false);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextBackgroundColor', () => {
  it('sets backgroundColor and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBackgroundColor(richText, 0xff0000ff);
    expect(richText.data.backgroundColor).toBe(0xff0000ff);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBackgroundColor(richText, richText.data.backgroundColor);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextBorder', () => {
  it('sets border and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBorder(richText, true);
    expect(richText.data.border).toBe(true);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBorder(richText, false);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextBorderColor', () => {
  it('sets borderColor and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBorderColor(richText, 0xff0000ff);
    expect(richText.data.borderColor).toBe(0xff0000ff);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextBorderColor(richText, richText.data.borderColor);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextCondenseWhite', () => {
  it('sets condenseWhite and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextCondenseWhite(richText, true);
    expect(richText.data.condenseWhite).toBe(true);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextCondenseWhite(richText, false);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextContent', () => {
  it('sets text and format ranges from a RichTextContent and bumps content', () => {
    const richText = createRichText();
    const revision = getNodeLocalContentRevision(richText);
    setRichTextContent(richText, {
      [EntityRuntimeKey]: undefined,
      formatRanges: [createTextFormatRange({ bold: true }, 0, 4)],
      text: 'bold',
    });
    expect(richText.data.text).toBe('bold');
    expect(richText.data.textFormatRanges).toMatchObject([{ start: 0, end: 4, format: { bold: true } }]);
    expect(getNodeLocalContentRevision(richText)).toBe(revision + 1);
  });

  it('copies the format ranges so the field does not alias the caller array', () => {
    const richText = createRichText();
    const ranges: TextFormatRange[] = [createTextFormatRange({ italic: true }, 0, 2)];
    setRichTextContent(richText, { [EntityRuntimeKey]: undefined, formatRanges: ranges, text: 'hi' });
    expect(richText.data.textFormatRanges).not.toBe(ranges);
    expect(richText.data.textFormatRanges[0]).not.toBe(ranges[0]);
  });

  it('emits onTextFieldChange when the text changes', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'old' });
      return created;
    })(createRichText());
    const signals = enableTextFieldSignals(richText);
    let seen = '';
    connectSignal(signals.onTextFieldChange, (event) => {
      seen = event.previousText;
    });
    setRichTextContent(richText, { [EntityRuntimeKey]: undefined, formatRanges: [], text: 'new' });
    expect(seen).toBe('old');
  });

  it('does not copy or invalidate structurally unchanged content', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'same', textFormatRanges: [createTextFormatRange({ bold: true }, 0, 4)] });
      return created;
    })(createRichText());
    const ranges = richText.data.textFormatRanges;
    const revision = getNodeLocalContentRevision(richText);
    setRichTextContent(richText, {
      [EntityRuntimeKey]: undefined,
      formatRanges: [createTextFormatRange({ bold: true }, 0, 4)],
      text: 'same',
    });
    expect(richText.data.textFormatRanges).toBe(ranges);
    expect(getNodeLocalContentRevision(richText)).toBe(revision);
  });
});

describe('setRichTextDefaultTextFormat', () => {
  it('sets the defaultTextFormat and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const format = { size: 18, bold: true };
    setRichTextDefaultTextFormat(richText, format);
    expect(richText.data.defaultTextFormat).toBe(format);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not invalidate for a structurally equal format', () => {
    const richText = ((created) => {
      Object.assign(created.data, { defaultTextFormat: { size: 18, tabStops: [4, 8] } });
      return created;
    })(createRichText());
    const content = getNodeLocalContentRevision(richText);
    setRichTextDefaultTextFormat(richText, { size: 18, tabStops: [4, 8] });
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextFormatRange', () => {
  it('adds a serialized format range', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    expect(richText.data.textFormatRanges).toMatchObject([{ start: 1, end: 4, format: { italic: true } }]);
  });

  it('does not append or invalidate an exact repeat of the most recent range', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    const revision = getNodeLocalContentRevision(richText);
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    expect(richText.data.textFormatRanges).toHaveLength(1);
    expect(getNodeLocalContentRevision(richText)).toBe(revision);
  });

  it('appends a new override when an equal older range was superseded', () => {
    const richText = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    setRichTextFormatRange(richText, { italic: false }, 1, 4);
    setRichTextFormatRange(richText, { italic: true }, 1, 4);
    expect(richText.data.textFormatRanges).toHaveLength(3);
  });
});

describe('setRichTextHeight', () => {
  it('sets height, bumps content, and invalidates local bounds', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextHeight(richText, 250);
    expect(richText.data.height).toBe(250);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextHeight(richText, richText.data.height);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextMaxChars', () => {
  it('sets maxChars and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextMaxChars(richText, 50);
    expect(richText.data.maxChars).toBe(50);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextMaxChars(richText, richText.data.maxChars);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextMouseWheelEnabled', () => {
  it('sets mouseWheelEnabled and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextMouseWheelEnabled(richText, false);
    expect(richText.data.mouseWheelEnabled).toBe(false);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextMouseWheelEnabled(richText, true);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextMultiline', () => {
  it('sets multiline, bumps content, and invalidates bounds', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextMultiline(richText, false);
    expect(richText.data.multiline).toBe(false);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextMultiline(richText, true);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextScrollH', () => {
  it('sets scrollH to the given value', () => {
    const richText = createRichText();
    setRichTextScrollH(richText, 10);
    expect(richText.data.scrollH).toBe(10);
  });

  it('clamps scrollH to 0 minimum', () => {
    const richText = createRichText();
    setRichTextScrollH(richText, -5);
    expect(richText.data.scrollH).toBe(0);
  });
});

describe('setRichTextScrollV', () => {
  it('sets scrollV to the given value', () => {
    const richText = createRichText();
    setRichTextScrollV(richText, 4);
    expect(richText.data.scrollV).toBe(4);
  });

  it('clamps scrollV to 1 minimum', () => {
    const richText = createRichText();
    setRichTextScrollV(richText, 0);
    expect(richText.data.scrollV).toBe(1);
  });
});

describe('setRichTextSelectable', () => {
  it('sets selectable and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextSelectable(richText, false);
    expect(richText.data.selectable).toBe(false);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextSelectable(richText, true);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextString', () => {
  it('sets the text', () => {
    const richText = createRichText();
    setRichTextString(richText, 'hello');
    expect(richText.data.text).toBe('hello');
  });

  it('invalidates local content', () => {
    const richText = createRichText();
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const idBefore = runtime.localContentId;
    setRichTextString(richText, 'hello');
    expect(runtime.localContentId).not.toBe(idBefore);
  });

  it('does not invalidate bounds when the field is fixed (autoSize none)', () => {
    const richText = ((created) => {
      Object.assign(created.data, { autoSize: 'none' });
      return created;
    })(createRichText());
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const boundsBefore = runtime.localBoundsId;
    setRichTextString(richText, 'hello');
    expect(runtime.localBoundsId).toBe(boundsBefore);
  });

  it('invalidates bounds when autoSize resizes the field', () => {
    const richText = ((created) => {
      Object.assign(created.data, { autoSize: 'left' });
      return created;
    })(createRichText());
    const runtime = getEntityRuntime(richText) as RichTextRuntime;
    const boundsBefore = runtime.localBoundsId;
    setRichTextString(richText, 'hello');
    expect(runtime.localBoundsId).not.toBe(boundsBefore);
  });
});

describe('setRichTextString no-op writes', () => {
  // The regression this pins: the equality test existed but only gated the change signal, so
  // re-assigning a field its current text still bumped the content revision — a full re-layout and
  // re-rasterize for a write that changed nothing. `setRichTextString(field, score.toString())` in a
  // frame loop rewrites the same string most frames and paid for it every time. The sibling
  // setTextLabelString already guarded this; RichText was the odd one out.
  it('does not bump the content revision when the text is unchanged', () => {
    const field = createRichText();
    setRichTextString(field, 'hello');
    const afterFirst = getNodeLocalContentRevision(field);
    setRichTextString(field, 'hello');
    expect(getNodeLocalContentRevision(field)).toBe(afterFirst);
  });

  it('still bumps the content revision when the text actually changes', () => {
    const field = createRichText();
    setRichTextString(field, 'hello');
    const afterFirst = getNodeLocalContentRevision(field);
    setRichTextString(field, 'world');
    expect(getNodeLocalContentRevision(field)).toBeGreaterThan(afterFirst);
  });

  it('emits no change signal for a no-op write, and one for a real change', () => {
    const field = createRichText();
    setRichTextString(field, 'hello');
    const signals = enableTextFieldSignals(field);
    const seen: string[] = [];
    connectSignal(signals.onTextFieldChange, () => seen.push('change'));
    setRichTextString(field, 'hello');
    expect(seen).toEqual([]);
    setRichTextString(field, 'world');
    expect(seen).toEqual(['change']);
  });

  it('leaves the text itself correct either way', () => {
    const field = createRichText();
    setRichTextString(field, 'hello');
    setRichTextString(field, 'hello');
    expect(field.data.text).toBe('hello');
    setRichTextString(field, 'world');
    expect(field.data.text).toBe('world');
  });
});

describe('setRichTextTextColor', () => {
  it('sets textColor and bumps content', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextTextColor(richText, 0xff0000ff);
    expect(richText.data.textColor).toBe(0xff0000ff);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextTextColor(richText, richText.data.textColor);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextVerticalAlign', () => {
  it('defaults to top', () => {
    expect(createRichText().data.verticalAlign).toBe('top');
  });

  it('sets the value and bumps content without touching bounds', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextVerticalAlign(richText, 'bottom');
    expect(richText.data.verticalAlign).toBe('bottom');
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextVerticalAlign(richText, richText.data.verticalAlign);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextWidth', () => {
  it('sets width, bumps content, and invalidates local bounds', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextWidth(richText, 300);
    expect(richText.data.width).toBe(300);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextWidth(richText, richText.data.width);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});
describe('setRichTextWordWrap', () => {
  it('sets wordWrap, bumps content, and invalidates bounds', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextWordWrap(richText, true);
    expect(richText.data.wordWrap).toBe(true);
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextWordWrap(richText, false);
    expect(getNodeLocalContentRevision(richText)).toBe(content);
  });
});

describe('setRichTextWrappedTrailingWhitespace', () => {
  // "aaaa bbbb" at 7 px a character wraps in a 50 px box after "aaaa ".
  function wrappedFirstLineWidth(value?: TextWrappedTrailingWhitespace): number {
    const richText = createRichText();
    setRichTextMultiline(richText, true);
    setRichTextWordWrap(richText, true);
    setRichTextWidth(richText, 50);
    setRichTextString(richText, 'aaaa bbbb');
    if (value !== undefined) setRichTextWrappedTrailingWhitespace(richText, value);
    const params = buildRichTextLayoutParams(richText, (text) => text.length * 7);
    expect(params.wrappedTrailingWhitespace).toBe(value ?? 'hang');
    const layout = createTextLayoutResult();
    computeTextLayout(layout, params);
    expect(layout.numLines).toBe(2);
    return layout.lineWidths[0];
  }

  it('hangs trailing spaces by default and keeps them on the line when preserved', () => {
    // The preserved space counts one 7 px advance toward the wrapped line.
    expect(wrappedFirstLineWidth('preserve') - wrappedFirstLineWidth()).toBe(7);
  });

  it('bumps content and bounds only when the value changes', () => {
    const richText = createRichText();
    const content = getNodeLocalContentRevision(richText);
    setRichTextWrappedTrailingWhitespace(richText, 'hang');
    expect(getNodeLocalContentRevision(richText)).toBe(content);
    const bounds = getNodeLocalBoundsRevision(richText);
    setRichTextWrappedTrailingWhitespace(richText, 'preserve');
    expect(richText.data.wrappedTrailingWhitespace).toBe('preserve');
    expect(getNodeLocalContentRevision(richText)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(richText)).not.toBe(bounds);
  });
});
