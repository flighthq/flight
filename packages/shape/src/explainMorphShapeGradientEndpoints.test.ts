import {
  explainMorphShapeGradientEndpoints,
  getMorphShapeGradientEndpointIssue,
} from './explainMorphShapeGradientEndpoints.ts';

describe('explainMorphShapeGradientEndpoints', () => {
  it('reports compatible equal-length gradient stops', () => {
    expect(
      explainMorphShapeGradientEndpoints(
        { colors: [0x000000ff], ratios: [0] },
        { colors: [0xffffffff], ratios: [255] },
      ),
    ).toStrictEqual({ endStopCount: 1, reason: 'ok', startStopCount: 1, supported: true });
  });

  it.each([
    [{ colors: [], ratios: [] }, { colors: [], ratios: [] }, 'empty-gradient'],
    [
      { colors: [0x000000ff], ratios: [] },
      { colors: [0x000000ff], ratios: [0] },
      'start-stop-component-count-mismatch',
    ],
    [
      { colors: [0x000000ff], ratios: [0] },
      { colors: [0x000000ff], ratios: [] },
      'end-stop-component-count-mismatch',
    ],
    [
      { colors: [0x000000ff], ratios: [0] },
      { colors: [0x000000ff, 0xffffffff], ratios: [0, 255] },
      'stop-count-mismatch',
    ],
  ])('reports incompatible topology as %s', (start, end, reason) => {
    expect(explainMorphShapeGradientEndpoints(start, end)).toMatchObject({ reason, supported: false });
  });
});

describe('getMorphShapeGradientEndpointIssue', () => {
  it('provides a string-free compatibility seam for paint construction', () => {
    expect(
      getMorphShapeGradientEndpointIssue(
        { colors: [0x000000ff], ratios: [0] },
        { colors: [0xffffffff], ratios: [255] },
      ),
    ).toBe(0);
  });
});
