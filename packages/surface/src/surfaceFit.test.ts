import { computeSurfaceFit, createSurfaceFit } from './surfaceFit.ts';

describe('computeSurfaceFit', () => {
  it('letterboxes wide content under contain, centring it vertically', () => {
    const out = createSurfaceFit();
    computeSurfaceFit(out, 400, 200, 800, 600, 'contain');
    expect(out).toEqual({ height: 400, scale: 2, width: 800, x: 0, y: 100 });
  });

  it('pillarboxes tall content under contain, centring it horizontally', () => {
    const out = createSurfaceFit();
    computeSurfaceFit(out, 300, 600, 800, 600, 'contain');
    expect(out).toEqual({ height: 600, scale: 1, width: 300, x: 250, y: 0 });
  });

  it('fills the container under cover and crops the overflow equally from both sides', () => {
    const out = createSurfaceFit();
    computeSurfaceFit(out, 400, 200, 800, 600, 'cover');
    expect(out).toEqual({ height: 600, scale: 3, width: 1200, x: -200, y: 0 });
  });

  it('keeps fractional scales and offsets unrounded', () => {
    const out = createSurfaceFit();
    computeSurfaceFit(out, 101, 51, 333, 100, 'contain');
    expect(out.scale).toBeCloseTo(100 / 51, 12);
    expect(out.width).toBeCloseTo((101 * 100) / 51, 10);
    expect(out.height).toBeCloseTo(100, 10);
    expect(out.x).toBeCloseTo((333 - (101 * 100) / 51) / 2, 10);
    expect(out.y).toBeCloseTo(0, 10);
  });

  it('collapses onto the container centre at scale 0 when either size has no area', () => {
    const out = createSurfaceFit();
    computeSurfaceFit(out, 0, 200, 800, 600, 'contain');
    expect(out).toEqual({ height: 0, scale: 0, width: 0, x: 400, y: 300 });
    computeSurfaceFit(out, 400, 200, 800, 0, 'cover');
    expect(out).toEqual({ height: 0, scale: 0, width: 0, x: 400, y: 0 });
  });
});

describe('createSurfaceFit', () => {
  it('starts with no area at scale 1', () => {
    expect(createSurfaceFit()).toEqual({ height: 0, scale: 1, width: 0, x: 0, y: 0 });
  });
});
