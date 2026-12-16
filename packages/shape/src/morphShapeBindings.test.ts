import { getNodeLocalBoundsRevision, getNodeLocalContentRevision } from '@flighthq/node/contract';
import { appendPathLineTo, appendPathMoveTo, createPath, createPathMorph } from '@flighthq/path/contract';

import { appendMorphShapePath, createMorphShape, setMorphShapeProgress } from './morphShape.ts';
import {
  restoreMorphShapePaintBindings,
  restoreMorphShapePathBindings,
  saveMorphShapePaintBindings,
  saveMorphShapePathBindings,
  setMorphShapePrimaryMorph,
} from './morphShapeBindings.ts';
import { appendMorphShapeBeginFill } from './morphShapePaint.ts';

describe('restoreMorphShapePaintBindings', () => {
  it('requires the same shape and layout and samples the saved endpoints at current progress', () => {
    const shape = createMorphShape(prepared());
    appendMorphShapeBeginFill(shape, { color: 0, alpha: 0 }, { color: 0, alpha: 1 });
    const saved = saveMorphShapePaintBindings(shape)!;
    shape.data.paintBindings.length = 0;
    setMorphShapeProgress(shape, 0.5);
    const revision = getNodeLocalContentRevision(shape);
    shape.data.commands[0] = 'other';
    expect(restoreMorphShapePaintBindings(shape, saved)).toBe(false);
    expect(getNodeLocalContentRevision(shape)).toBe(revision);
    expect(shape.data.paintBindings).toHaveLength(0);
    shape.data.commands[0] = 'beginFill';
    expect(restoreMorphShapePaintBindings(shape, saved)).toBe(true);
    expect(shape.data.commands[3]).toBe(0.5);
    expect(getNodeLocalContentRevision(shape)).toBe(revision + 1);
  });
});

describe('restoreMorphShapePathBindings', () => {
  it('rejects another owner or obsolete primary and reuses a compatible snapshot', () => {
    const morph = prepared();
    const shape = createMorphShape(morph);
    const saved = saveMorphShapePathBindings(shape)!;
    expect(restoreMorphShapePathBindings(createMorphShape(morph), saved)).toBe(false);
    shape.data.pathBindings.length = 0;
    expect(setMorphShapePrimaryMorph(shape, prepared())).toBe(false);
    expect(restoreMorphShapePathBindings(shape, saved)).toBe(true);
    expect(restoreMorphShapePathBindings(shape, saved)).toBe(true);
    const replacement = prepared();
    expect(setMorphShapePrimaryMorph(shape, replacement)).toBe(true);
    expect(restoreMorphShapePathBindings(shape, saved)).toBe(false);
    expect(shape.data.pathBindings[0].morph).toBe(replacement);
  });
});

describe('saveMorphShapePaintBindings', () => {
  it('rejects invalid arities and truncated paint commands', () => {
    const shape = createMorphShape(prepared());
    for (const arity of [NaN, Infinity, -1, 1, 2.5, 8]) {
      shape.data.commands = ['beginFill', arity, 0, 1];
      expect(saveMorphShapePaintBindings(shape)).toBeNull();
    }
  });
});

describe('saveMorphShapePathBindings', () => {
  it('refuses an incomplete drawPath without changing the primary', () => {
    const morph = prepared();
    const shape = createMorphShape(morph);
    shape.data.commands = ['drawPath', 2, [], []];
    expect(saveMorphShapePathBindings(shape)).toBeNull();
    expect(setMorphShapePrimaryMorph(shape, prepared())).toBe(false);
    expect(shape.data.morph).toBe(morph);
  });
});

describe('setMorphShapePrimaryMorph', () => {
  it('samples the replacement into the live path at current progress and invalidates once', () => {
    const shape = createMorphShape(prepared());
    const path = appendMorphShapePath(shape);
    setMorphShapeProgress(shape, 0.5);
    const content = getNodeLocalContentRevision(shape);
    const bounds = getNodeLocalBoundsRevision(shape);
    expect(setMorphShapePrimaryMorph(shape, prepared(4))).toBe(true);
    expect(shape.data.path).toBe(path);
    expect(shape.data.commands[3]).toBe(path.data);
    expect(path.data.slice(-2)).toEqual([5, 6]);
    expect(getNodeLocalContentRevision(shape)).toBe(content + 1);
    expect(getNodeLocalBoundsRevision(shape)).toBe(bounds + 1);
  });
});

function prepared(x = 2) {
  const start = createPath();
  const end = createPath();
  appendPathMoveTo(start, 0, 0);
  appendPathLineTo(start, x, x);
  appendPathMoveTo(end, 0, 0);
  appendPathLineTo(end, x + 2, x + 4);
  return createPathMorph(start, end)!;
}
