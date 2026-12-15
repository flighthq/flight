import { createRectangle } from '@flighthq/geometry/contract';
import {
  getNodeLocalBoundsRevision,
  getNodeLocalContentRevision,
  getNodeLocalTransformRevision,
} from '@flighthq/node/contract';
import type { Node, PartialNode } from '@flighthq/node/contract';
import { computeTextLayout, createTextLayoutResult, setTextLayoutMeasureProvider } from '@flighthq/textlayout/contract';
import type { TextWrappedTrailingWhitespace } from '@flighthq/textlayout/contract';

import {
  appendTextLabelString,
  computeTextLabelLocalBoundsRectangle,
  createTextLabel,
  createTextLabelData,
  createTextLabelRuntime,
  getTextLabelFormat,
  getTextLabelRuntime,
  getTextLabelString,
  initializeTextLabelData,
  setTextLabelAutoSize,
  setTextLabelFormat,
  setTextLabelHeight,
  setTextLabelString,
  setTextLabelVerticalAlign,
  setTextLabelWidth,
  setTextLabelWrappedTrailingWhitespace,
} from './textLabel.ts';
import type { TextLabel } from './types.ts';
import { TextLabelKind } from './types.ts';

describe('appendTextLabelString', () => {
  it('appends the value to the existing text', () => {
    const text = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createTextLabel());
    appendTextLabelString(text, ' world');
    expect(text.data.text).toBe('hello world');
  });

  it('invalidates local content after append', () => {
    const text = ((created) => {
      Object.assign(created.data, { text: 'hi' });
      return created;
    })(createTextLabel());
    const content = getNodeLocalContentRevision(text);
    appendTextLabelString(text, '!');
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
  });

  it('does not invalidate when value is empty', () => {
    const text = ((created) => {
      Object.assign(created.data, { text: 'hi' });
      return created;
    })(createTextLabel());
    const content = getNodeLocalContentRevision(text);
    appendTextLabelString(text, '');
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});

describe('computeTextLabelLocalBoundsRectangle', () => {
  afterEach(() => {
    setTextLayoutMeasureProvider(null);
  });

  it('sets out dimensions from data width and height when autoSize is none', () => {
    const text = ((created) => {
      Object.assign(created.data, { width: 200, height: 50 });
      return created;
    })(createTextLabel());
    const out = createRectangle();
    computeTextLabelLocalBoundsRectangle(out, text);
    expect(out.x).toBe(0);
    expect(out.width).toBe(200);
    expect(out.height).toBe(50);
  });

  it('grows to the measured single run under autoSize left, anchored at the origin', () => {
    setTextLayoutMeasureProvider((value) => value.length * 7);
    const text = ((created) => {
      Object.assign(created.data, { autoSize: 'left', width: 200, height: 50 });
      return created;
    })(createTextLabel());
    setTextLabelString(text, 'hi');
    const out = createRectangle();
    computeTextLabelLocalBoundsRectangle(out, text);
    expect(out.x).toBe(0);
    expect(out.width).toBeGreaterThan(0);
    expect(out.width).toBeLessThan(200);
  });

  it('falls back to the fixed box under autoSize when no measure provider exists', () => {
    const text = ((created) => {
      Object.assign(created.data, { autoSize: 'left', width: 200, height: 50 });
      return created;
    })(createTextLabel());
    setTextLabelString(text, 'hi');
    const out = createRectangle();
    computeTextLabelLocalBoundsRectangle(out, text);
    expect(out.width).toBe(200);
    expect(out.height).toBe(50);
  });
});

describe('createTextLabel', () => {
  let text: TextLabel;

  beforeEach(() => {
    text = createTextLabel();
  });

  it('initializes default values', () => {
    expect(text.data.text).toBe('');
    expect(text.data.autoSize).toBe('none');
    expect(text.data.width).toBe(100);
    expect(text.data.height).toBe(100);
    expect(text.data.textFormat).not.toBeNull();
    expect(text.kind).toStrictEqual(TextLabelKind);
  });

  it('allows pre-defined values', () => {
    const base: PartialNode<TextLabel> = {
      data: {
        autoSize: 'left',
        text: 'foo',
        width: 300,
        height: 40,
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
    })(createTextLabel(), base);
    expect(obj.data.autoSize).toStrictEqual(base.data!.autoSize);
    expect(obj.data.text).toStrictEqual(base.data!.text);
    expect(obj.data.width).toBe(300);
    expect(obj.data.height).toBe(40);
  });

  it('returns a new object for better hidden-class performance', () => {
    const base = {};
    const obj = createTextLabel();
    expect(obj).not.toStrictEqual(base);
  });
});

describe('createTextLabelData', () => {
  it('returns default values', () => {
    const data = createTextLabelData();
    expect(data.antialiasing).toBe('greyscale');
    expect(data.autoSize).toBe('none');
    expect(data.fractionalPositioning).toBe(true);
    expect(data.height).toBe(100);
    expect(data.hinting).toBe('light');
    expect(data.rasterScale).toBe(1);
    expect(data.rasterScaleMode).toBe('display');
    expect(data.smoothing).toBe(true);
    expect(data.text).toBe('');
    expect(data.textFormat).not.toBeNull();
    expect(data.width).toBe(100);
  });

  it('allows pre-defined values', () => {
    const data = Object.assign(createTextLabelData(), { autoSize: 'left', text: 'hello', width: 250, height: 30 });
    expect(data.autoSize).toBe('left');
    expect(data.text).toBe('hello');
    expect(data.width).toBe(250);
    expect(data.height).toBe(30);
  });
});

describe('createTextLabelRuntime', () => {
  it('returns a non-null runtime', () => {
    const runtime = createTextLabelRuntime();
    expect(runtime).not.toBeNull();
  });

  it('starts without attached layout runtime state', () => {
    const runtime = createTextLabelRuntime();
    expect(runtime.textLayout).toBeNull();
  });

  it('uses computeTextLabelLocalBoundsRectangle', () => {
    const runtime = createTextLabelRuntime();
    expect(runtime.computeLocalBoundsRectangle).toStrictEqual(computeTextLabelLocalBoundsRectangle);
  });
});

describe('getTextLabelFormat', () => {
  it('returns the textFormat field', () => {
    const format = { size: 24, bold: true };
    const text = ((created) => {
      Object.assign(created.data, { textFormat: format });
      return created;
    })(createTextLabel());
    expect(getTextLabelFormat(text)).toBe(text.data.textFormat);
  });
});

describe('getTextLabelRuntime', () => {
  it('returns the runtime for a TextLabel', () => {
    const text = createTextLabel();
    const runtime = getTextLabelRuntime(text);
    expect(runtime).not.toBeNull();
  });
});

describe('getTextLabelString', () => {
  it('returns the text field', () => {
    const text = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createTextLabel());
    expect(getTextLabelString(text)).toBe('hello');
  });
});

describe('initializeTextLabelData', () => {
  it('is the construction initializer of createTextLabelData', () => {
    expect(typeof initializeTextLabelData).toBe('function');
  });
});

describe('setTextLabelAutoSize', () => {
  it('sets autoSize, bumps content, and invalidates local bounds', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelAutoSize(text, 'left');
    expect(text.data.autoSize).toBe('left');
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    setTextLabelAutoSize(text, 'none');
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});

describe('setTextLabelFormat', () => {
  it('sets the format and bumps content without touching bounds', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    const format = { size: 24 };
    setTextLabelFormat(text, format);
    expect(text.data.textFormat).toBe(format);
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).toBe(bounds);
  });
});

describe('setTextLabelHeight', () => {
  it('sets height, bumps content, and invalidates local bounds', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelHeight(text, 250);
    expect(text.data.height).toBe(250);
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    setTextLabelHeight(text, text.data.height);
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});

describe('setTextLabelString', () => {
  it('sets text and bumps content without touching bounds under autoSize none', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelString(text, 'hello');
    expect(text.data.text).toBe('hello');
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).toBe(bounds);
  });

  it('also invalidates bounds under autoSize (the box is measured from the text)', () => {
    const text = ((created) => {
      Object.assign(created.data, { autoSize: 'left' });
      return created;
    })(createTextLabel());
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelString(text, 'hello');
    expect(getNodeLocalBoundsRevision(text)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const text = ((created) => {
      Object.assign(created.data, { text: 'same' });
      return created;
    })(createTextLabel());
    const content = getNodeLocalContentRevision(text);
    setTextLabelString(text, 'same');
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});

describe('setTextLabelVerticalAlign', () => {
  it('defaults to top', () => {
    expect(createTextLabel().data.verticalAlign).toBe('top');
  });

  it('sets the value and bumps content without touching bounds', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelVerticalAlign(text, 'middle');
    expect(text.data.verticalAlign).toBe('middle');
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const text = ((created) => {
      Object.assign(created.data, { verticalAlign: 'bottom' });
      return created;
    })(createTextLabel());
    const content = getNodeLocalContentRevision(text);
    setTextLabelVerticalAlign(text, 'bottom');
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});
describe('setTextLabelWidth', () => {
  it('sets width, bumps content, and invalidates local bounds', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    const bounds = getNodeLocalBoundsRevision(text);
    setTextLabelWidth(text, 300);
    expect(text.data.width).toBe(300);
    expect(getNodeLocalContentRevision(text)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(text)).not.toBe(bounds);
  });

  it('does not bump content when the value is unchanged', () => {
    const text = createTextLabel();
    const content = getNodeLocalContentRevision(text);
    setTextLabelWidth(text, text.data.width);
    expect(getNodeLocalContentRevision(text)).toBe(content);
  });
});

describe('setTextLabelWrappedTrailingWhitespace', () => {
  // "aaaa bbbb" at 7 px a character is wider than a 50 px label.
  function labelLayout(value: TextWrappedTrailingWhitespace): [number, number[]] {
    const label = createTextLabel();
    setTextLabelWidth(label, 50);
    setTextLabelString(label, 'aaaa bbbb');
    setTextLabelWrappedTrailingWhitespace(label, value);
    const params = getTextLabelRuntime(label).buildTextLayoutParams(label, (text) => text.length * 7);
    expect(params.wrappedTrailingWhitespace).toBe(value);
    const layout = createTextLayoutResult();
    computeTextLayout(layout, params);
    return [layout.numLines, [...layout.lineWidths]];
  }

  it('reaches layout without wrapping or changing a label', () => {
    // A label never wraps automatically, so the option has no visual effect on it.
    const hung = labelLayout('hang');
    expect(hung[0]).toBe(1);
    expect(labelLayout('preserve')).toEqual(hung);
  });

  it('bumps content and bounds only when the value changes', () => {
    const label = createTextLabel();
    const content = getNodeLocalContentRevision(label);
    setTextLabelWrappedTrailingWhitespace(label, 'hang');
    expect(getNodeLocalContentRevision(label)).toBe(content);
    const bounds = getNodeLocalBoundsRevision(label);
    setTextLabelWrappedTrailingWhitespace(label, 'preserve');
    expect(label.data.wrappedTrailingWhitespace).toBe('preserve');
    expect(getNodeLocalContentRevision(label)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(label)).not.toBe(bounds);
  });
});
